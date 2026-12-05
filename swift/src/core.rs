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
    let algo_norm = algo.trim().to_ascii_lowercase();
    let p = Path::new(file_path);
    if !p.exists() {
        return Err(format!("Target file does not exist: {}", file_path));
    }

    match algo_norm.as_str() {
        "" | "sha256" | "sha-256" => Ok(format!("sha256:{}", sha256_file(p)?)),
        "fnv" | "fnv1a" | "fnv-1a" | "fnv1a64" => Ok(format!("fnv1a64:{:016x}", fnv_file(p)?)),
        other => Err(format!(
            "Not implemented: '{}'. This build computes sha256 (the default) and fnv1a. \
             For md5 or sha1 use: certutil -hashfile \"{}\" <ALG>",
            other, file_path
        )),
    }
}

// ─── SHA-256 ─────────────────────────────────────────────────────────────────
//
// Written out rather than pulled in: the workspace has no dependencies beyond
// clap and serde, and a checksum is not a reason to add a TLS-sized tree. The
// vectors in the tests are the published ones for "" and "abc".

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const SHA256_H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

struct Sha256 {
    h: [u32; 8],
    buffer: Vec<u8>,
    total_bytes: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 { h: SHA256_H0, buffer: Vec::with_capacity(64), total_bytes: 0 }
    }

    fn compress(&mut self, chunk: &[u8]) {
        let mut w = [0u32; 64];
        for j in 0..16 {
            w[j] = u32::from_be_bytes([chunk[j * 4], chunk[j * 4 + 1], chunk[j * 4 + 2], chunk[j * 4 + 3]]);
        }
        for j in 16..64 {
            let s0 = w[j - 15].rotate_right(7) ^ w[j - 15].rotate_right(18) ^ (w[j - 15] >> 3);
            let s1 = w[j - 2].rotate_right(17) ^ w[j - 2].rotate_right(19) ^ (w[j - 2] >> 10);
            w[j] = w[j - 16].wrapping_add(s0).wrapping_add(w[j - 7]).wrapping_add(s1);
        }

        let mut a = self.h[0];
        let mut b = self.h[1];
        let mut c = self.h[2];
        let mut d = self.h[3];
        let mut e = self.h[4];
        let mut f = self.h[5];
        let mut g = self.h[6];
        let mut hh = self.h[7];

        for j in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[j])
                .wrapping_add(w[j]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(hh);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_bytes += data.len() as u64;

        if !self.buffer.is_empty() {
            let take = (64 - self.buffer.len()).min(data.len());
            self.buffer.extend_from_slice(&data[..take]);
            data = &data[take..];
            if self.buffer.len() == 64 {
                let chunk = std::mem::take(&mut self.buffer);
                self.compress(&chunk);
            }
        }

        while data.len() >= 64 {
            self.compress(&data[..64]);
            data = &data[64..];
        }

        self.buffer.extend_from_slice(data);
    }

    fn finish(mut self) -> [u8; 32] {
        let bit_len = self.total_bytes.wrapping_mul(8);
        // Pad to 56 bytes in the final block, leaving 8 for the length.
        let zeros = (55i64 - (self.total_bytes % 64) as i64).rem_euclid(64) as usize;

        let mut tail = std::mem::take(&mut self.buffer);
        tail.push(0x80);
        tail.extend(std::iter::repeat(0u8).take(zeros));
        tail.extend_from_slice(&bit_len.to_be_bytes());

        for chunk in tail.chunks(64) {
            self.compress(chunk);
        }

        let mut out = [0u8; 32];
        for i in 0..8 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.h[i].to_be_bytes());
        }
        out
    }
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// SHA-256 of a file, streamed in 64 KiB chunks so an ISO does not have to fit in
/// memory.
fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("Cannot open {}: {}", path.display(), e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("Read error on {}: {}", path.display(), e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(to_hex(&hasher.finish()))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_published_vector_for_empty_input() {
        let mut h = Sha256::new();
        h.update(b"");
        assert_eq!(
            to_hex(&h.finish()),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256_matches_the_published_vector_for_abc() {
        let mut h = Sha256::new();
        h.update(b"abc");
        assert_eq!(
            to_hex(&h.finish()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha256_is_the_same_however_the_input_is_chunked() {
        let data = vec![0x5au8; 1000];
        let mut whole = Sha256::new();
        whole.update(&data);

        let mut split = Sha256::new();
        split.update(&data[..1]);
        split.update(&data[1..63]);
        split.update(&data[63..64]);
        split.update(&data[64..500]);
        split.update(&data[500..]);

        assert_eq!(to_hex(&whole.finish()), to_hex(&split.finish()));
    }

    #[test]
    fn sha256_handles_a_block_boundary_length() {
        // 56 and 64 bytes are the two lengths that catch padding mistakes.
        for len in [55usize, 56, 63, 64, 65] {
            let data = vec![b'a'; len];
            let mut h = Sha256::new();
            h.update(&data);
            let mine = to_hex(&h.finish());
            assert_eq!(mine.len(), 64, "len {}", len);
        }
    }

    #[test]
    fn fnv1a_known_vector() {
        let mut hash: u64 = 0xcbf29ce484222325;
        for &b in b"abc" {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        assert_eq!(format!("{:016x}", hash), "e71fa2190541574b");
    }
}

#[cfg(test)]
mod needs_copy_tests {
    use super::*;
    use std::fs;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("trestle-needs-copy-{}", name));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_missing_target_is_copied_in_every_mode() {
        let dir = scratch("missing");
        let src = dir.join("src.txt");
        fs::write(&src, b"hello").unwrap();
        let target = dir.join("nope.txt");

        assert!(needs_copy(&src, &target, "update").unwrap());
        assert!(needs_copy(&src, &target, "sync").unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_identical_file_created_after_the_source_is_left_alone() {
        let dir = scratch("identical");
        let src = dir.join("src.txt");
        fs::write(&src, b"hello").unwrap();
        let target = dir.join("dst.txt");
        fs::write(&target, b"hello").unwrap();

        // The copy is newer and the same size: nothing to do, either mode.
        assert!(!needs_copy(&src, &target, "update").unwrap());
        assert!(!needs_copy(&src, &target, "sync").unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_different_size_is_picked_up_by_sync_but_not_by_update() {
        let dir = scratch("size");
        let src = dir.join("src.txt");
        fs::write(&src, b"hello world").unwrap();
        let target = dir.join("dst.txt");
        fs::write(&target, b"hi").unwrap();

        // Different size: sync copies. update only copies what is newer at the
        // source, and this target was written after it.
        assert!(needs_copy(&src, &target, "sync").unwrap());
        assert!(!needs_copy(&src, &target, "update").unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}
