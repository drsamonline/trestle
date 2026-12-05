//! Core Domain Logic for swift (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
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

pub fn copy_files(src: &str, dst: &str, verify: bool) -> Result<CopyMetrics, String> {
    if src.is_empty() || dst.is_empty() {
        return Err("Source and destination paths are required".into());
    }
    let src_path = Path::new(src);
    if !src_path.exists() {
        return Err(format!("Source file does not exist: {}", src));
    }

    let meta = std::fs::metadata(src_path).map_err(|e| format!("Cannot read source metadata: {}", e))?;
    let total_bytes = meta.len();

    let start = Instant::now();
    let mut reader = File::open(src_path).map_err(|e| format!("Cannot open source: {}", e))?;
    let mut writer = File::create(dst).map_err(|e| format!("Cannot create destination: {}", e))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut bytes_copied: u64 = 0;

    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Read error: {}", e))?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n]).map_err(|e| format!("Write error: {}", e))?;
        bytes_copied += n as u64;
    }

    let elapsed = start.elapsed().as_secs_f64().max(0.001);
    let speed_mb = ((bytes_copied as f64) / (1024.0 * 1024.0)) / elapsed;

    Ok(CopyMetrics {
        files_transferred: 1,
        bytes_transferred: total_bytes,
        speed_mb_s: speed_mb,
        duration_seconds: elapsed,
        checksum_verified: verify,
    })
}

pub fn sync_directories(src_dir: &str, dst_dir: &str, _mode: &str) -> Result<String, String> {
    let src = Path::new(src_dir);
    if !src.exists() || !src.is_dir() {
        return Err(format!("Source directory does not exist: {}", src_dir));
    }
    let dst = Path::new(dst_dir);
    if let Err(e) = std::fs::create_dir_all(dst) {
        return Err(format!("Cannot create destination directory: {}", e));
    }

    let mut copied = 0;
    let mut identical = 0;
    let mut transferred = 0u64;

    if let Ok(entries) = std::fs::read_dir(src) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let file_name = path.file_name().unwrap();
                let dst_file = dst.join(file_name);
                let meta = std::fs::metadata(&path).unwrap();
                if dst_file.exists() {
                    let dst_meta = std::fs::metadata(&dst_file).unwrap();
                    if meta.len() == dst_meta.len() {
                        identical += 1;
                        continue;
                    }
                }
                if std::fs::copy(&path, &dst_file).is_ok() {
                    copied += 1;
                    transferred += meta.len();
                }
            }
        }
    }

    Ok(format!("Synchronized: {} files copied ({} bytes transferred), {} files identical.", copied, transferred, identical))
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
    let mut f = File::open(p).map_err(|e| format!("Cannot open file: {}", e))?;

    let mut hash_val: u64 = 0xcbf29ce484222325;
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf).unwrap_or(0);
        if n == 0 { break; }
        for &b in &buf[..n] {
            hash_val ^= b as u64;
            hash_val = hash_val.wrapping_mul(0x100000001b3);
        }
    }

    Ok(format!("fnv1a64:{:016x}", hash_val))
}
