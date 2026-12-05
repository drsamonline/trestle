//! Core Domain Logic for swift (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyMetrics {
    pub files_transferred: usize,
    pub bytes_transferred: u64,
    pub speed_mb_s: f64,
    pub duration_seconds: f64,
    pub checksum_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct SyncReport {
    pub files_copied: usize,
    pub files_identical: usize,
    pub bytes_transferred: u64,
}

/// Every file under `root`, recursively.
fn collect_files(root: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(root)
        .map_err(|e| format!("Cannot read {}: {}", root.display(), e))?;
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(ft) if ft.is_dir() => collect_files(&path, out)?,
            Ok(ft) if ft.is_file() => out.push(path),
            _ => {}
        }
    }
    Ok(())
}

/// Copy one file, creating parent directories. Returns the byte count.
fn copy_one(src: &Path, dst: &Path) -> Result<u64, String> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create {}: {}", parent.display(), e))?;
    }
    let mut reader = File::open(src).map_err(|e| format!("Cannot open {}: {}", src.display(), e))?;
    let mut writer = File::create(dst).map_err(|e| format!("Cannot create {}: {}", dst.display(), e))?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut copied = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Read error on {}: {}", src.display(), e))?;
        if n == 0 {
            break;
        }
        writer
            .write_all(&buf[..n])
            .map_err(|e| format!("Write error on {}: {}", dst.display(), e))?;
        copied += n as u64;
    }
    writer.flush().map_err(|e| format!("Flush error on {}: {}", dst.display(), e))?;
    Ok(copied)
}

fn mb_per_second(bytes: u64, seconds: f64) -> f64 {
    ((bytes as f64) / (1024.0 * 1024.0)) / seconds.max(0.001)
}

/// How many workers to start. Capped at 8: past that, a file copy is bound by
/// the disk, not by the CPU, and extra threads only add contention.
fn worker_count(files: usize) -> usize {
    let hw = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    hw.clamp(1, 8).min(files.max(1))
}

/// True when the copy at `dst` is byte-identical to `src`, by FNV-1a.
fn verify_copy(src: &Path, dst: &Path) -> Result<bool, String> {
    Ok(fnv_file(src)? == fnv_file(dst)?)
}

/// FNV-1a over a whole file.
fn fnv_file(path: &Path) -> Result<u64, String> {
    let mut f = File::open(path).map_err(|e| format!("Cannot open {}: {}", path.display(), e))?;
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("Read error on {}: {}", path.display(), e))?;
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(hash)
}

/// Copy a file, or a directory tree.
///
/// The old version copied one file in a single-threaded loop and called itself
/// "high-speed parallel file copy". A single file cannot be copied in parallel
/// without overlapped I/O, which this does not do — so for a file it stays a
/// plain 256 KiB buffered copy, and says so. For a **directory** the files are
/// genuinely copied by `worker_count()` threads pulling from a shared queue.
///
/// `verify` re-reads both sides and compares FNV-1a. That is a corruption check,
/// not a cryptographic one — see `calculate_hash`.
pub fn copy_files(src: &str, dst: &str, verify: bool) -> Result<CopyMetrics, String> {
    if src.is_empty() || dst.is_empty() {
        return Err("Source and destination paths are required".into());
    }
    let src_path = Path::new(src);
    if !src_path.exists() {
        return Err(format!("Source does not exist: {}", src));
    }
    let start = Instant::now();

    // ── one file ────────────────────────────────────────────────────────────
    if src_path.is_file() {
        let dst_path = Path::new(dst);
        let bytes = copy_one(src_path, dst_path)?;
        let elapsed = start.elapsed().as_secs_f64().max(0.001);
        let checksum_verified = if verify {
            if !verify_copy(src_path, dst_path)? {
                return Err(format!("Verification failed: {} does not match {}", dst, src));
            }
            true
        } else {
            false
        };
        return Ok(CopyMetrics {
            files_transferred: 1,
            bytes_transferred: bytes,
            speed_mb_s: mb_per_second(bytes, elapsed),
            duration_seconds: elapsed,
            checksum_verified,
        });
    }

    // ── a tree ──────────────────────────────────────────────────────────────
    let mut files = Vec::new();
    collect_files(src_path, &mut files)?;
    if files.is_empty() {
        return Err(format!("No files found under {}", src));
    }
    let dst_root = Path::new(dst);
    std::fs::create_dir_all(dst_root)
        .map_err(|e| format!("Cannot create {}: {}", dst_root.display(), e))?;

    let mut jobs: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::with_capacity(files.len());
    for f in &files {
        let rel = f
            .strip_prefix(src_path)
            .map_err(|e| format!("Cannot make {} relative: {}", f.display(), e))?;
        jobs.push((f.clone(), dst_root.join(rel)));
    }

    let next = AtomicUsize::new(0);
    let bytes = AtomicU64::new(0);
    let errors: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let workers = worker_count(jobs.len());

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= jobs.len() {
                    break;
                }
                let (from, to) = &jobs[i];
                match copy_one(from, to) {
                    Ok(n) => {
                        bytes.fetch_add(n, Ordering::Relaxed);
                    }
                    Err(e) => {
                        if let Ok(mut g) = errors.lock() {
                            g.push(e);
                        }
                    }
                }
            });
        }
    });

    if let Ok(g) = errors.lock() {
        if !g.is_empty() {
            return Err(format!(
                "{} of {} files failed. First error: {}",
                g.len(),
                jobs.len(),
                g[0]
            ));
        }
    }

    let mut checksum_verified = false;
    if verify {
        let mut bad: Vec<String> = Vec::new();
        for (from, to) in &jobs {
            if !verify_copy(from, to)? {
                bad.push(from.display().to_string());
            }
        }
        if !bad.is_empty() {
            return Err(format!(
                "Verification failed for {} of {} files. First: {}",
                bad.len(),
                jobs.len(),
                bad[0]
            ));
        }
        checksum_verified = true;
    }

    let total = bytes.load(Ordering::Relaxed);
    let elapsed = start.elapsed().as_secs_f64().max(0.001);
    Ok(CopyMetrics {
        files_transferred: jobs.len(),
        bytes_transferred: total,
        speed_mb_s: mb_per_second(total, elapsed),
        duration_seconds: elapsed,
        checksum_verified,
    })
}

/// Whether a source file needs to reach `target`, for a given mode.
///
/// `update` copies only when the source is newer. `sync` also copies when the
/// size differs, which catches an edited file with a preserved timestamp.
/// Neither deletes anything in the destination — a mirror mode that removes
/// files is a different command with a different warning.
fn needs_copy(src: &Path, target: &Path, mode: &str) -> Result<bool, String> {
    if !target.exists() {
        return Ok(true);
    }
    let src_meta = std::fs::metadata(src).map_err(|e| format!("Cannot stat {}: {}", src.display(), e))?;
    let dst_meta = std::fs::metadata(target).map_err(|e| format!("Cannot stat {}: {}", target.display(), e))?;
    let src_time = src_meta.modified().ok();
    let dst_time = dst_meta.modified().ok();
    let newer = match (src_time, dst_time) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    };
    if mode == "update" {
        return Ok(newer);
    }
    Ok(newer || src_meta.len() != dst_meta.len())
}

/// Compare or synchronise two trees, recursively.
///
/// * `diff`   — report what would change; touch nothing.
/// * `update` — copy files that are missing or newer at the source.
/// * `sync`   — copy files that are missing, newer, or a different size.
///
/// The old version ignored `mode` entirely, read only the top level, and called
/// that synchronising a tree.
pub fn sync_directories(src_dir: &str, dst_dir: &str, mode: &str) -> Result<String, String> {
    let mode = mode.trim().to_ascii_lowercase();
    if !matches!(mode.as_str(), "diff" | "update" | "sync") {
        return Err(format!(
            "Unknown mode '{}'. Use diff (report only), update (newer files) or sync (missing, newer or different size).",
            mode
        ));
    }
    let src = Path::new(src_dir);
    if !src.exists() || !src.is_dir() {
        return Err(format!("Source directory does not exist: {}", src_dir));
    }
    let dst = Path::new(dst_dir);
    if mode != "diff" {
        std::fs::create_dir_all(dst)
            .map_err(|e| format!("Cannot create {}: {}", dst_dir, e))?;
    }

    let mut files = Vec::new();
    collect_files(src, &mut files)?;

    let mut pending = 0usize;
    let mut identical = 0usize;
    let mut planned_bytes = 0u64;
    let mut copied = 0usize;
    let mut transferred = 0u64;

    for f in &files {
        let rel = f
            .strip_prefix(src)
            .map_err(|e| format!("Cannot make {} relative: {}", f.display(), e))?;
        let target = dst.join(rel);
        if !needs_copy(f, &target, &mode)? {
            identical += 1;
            continue;
        }
        pending += 1;
        let size = std::fs::metadata(f).map(|m| m.len()).unwrap_or(0);
        planned_bytes += size;
        if mode == "diff" {
            continue;
        }
        copy_one(f, &target)?;
        copied += 1;
        transferred += size;
    }

    Ok(match mode.as_str() {
        "diff" => format!(
            "Diff: {} of {} files would be copied ({} bytes), {} already up to date. Nothing was changed.",
            pending,
            files.len(),
            planned_bytes,
            identical
        ),
        "update" => format!(
            "Updated: {} files copied ({} bytes), {} already current.",
            copied, transferred, identical
        ),
        _ => format!(
            "Synchronised: {} files copied ({} bytes), {} already identical.",
            copied, transferred, identical
        ),
    })
}

pub fn calculate_hash(file_path: &str, algo: &str) -> Result<String, String> {
    // This computes FNV-1a, a fast non-cryptographic hash. It used to be
    // described as a "cryptographic checksum" and the same 64-bit value was
    // printed twice (the second half rotated) so the output looked like a
    // 128-bit digest. Anyone verifying a download against that number was
    // checking nothing. Until real SHA-256 lands, say what this is.
    let algo_norm = algo.trim().to_ascii_lowercase();
    if !matches!(algo_norm.as_str(), "" | "fnv" | "fnv1a" | "fnv-1a" | "fnv1a64") {
        return Err(format!(
            "Not implemented: '{}' is not available in this build. It computes FNV-1a (64-bit) only, \
             which is not cryptographic and must not be used to verify a download. Re-run with \
             --algo fnv1a, or use: certutil -hashfile \"{}\" SHA256",
            algo, file_path
        ));
    }
    let p = Path::new(file_path);
    if !p.exists() {
        return Err(format!("Target file does not exist: {}", file_path));
    }
    Ok(format!("fnv1a64:{:016x}", fnv_file(p)?))
}
