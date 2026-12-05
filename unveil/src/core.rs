//! Core Domain Logic for unveil (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveDetection {
    pub format: String,
    pub magic_header: String,
    pub is_installer: bool,
    pub compression_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveEntry {
    pub path: String,
    pub uncompressed_size: u64,
    pub compressed_size: u64,
    pub is_directory: bool,
}

pub fn detect_format(file_path: &str) -> Result<ArchiveDetection, String> {
    if file_path.is_empty() {
        return Err("File path cannot be empty".into());
    }
    let p = Path::new(file_path);
    if !p.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }

    let mut buf = [0u8; 16];
    let mut f = File::open(p).map_err(|e| format!("Failed to open file: {}", e))?;
    let bytes_read = f.read(&mut buf).unwrap_or(0);
    if bytes_read < 4 {
        return Err("File too small to identify format".into());
    }

    let hex = buf[..bytes_read.min(8)]
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ");

    // Magic number matching
    if buf[0] == 0x50 && buf[1] == 0x4B && buf[2] == 0x03 && buf[3] == 0x04 {
        Ok(ArchiveDetection {
            format: "ZIP Compressed Archive".into(),
            magic_header: hex,
            is_installer: false,
            compression_type: "Deflate / Deflate64".into(),
        })
    } else if bytes_read >= 6 && buf[0] == 0x37 && buf[1] == 0x7A && buf[2] == 0xBC && buf[3] == 0xAF && buf[4] == 0x27 && buf[5] == 0x1C {
        Ok(ArchiveDetection {
            format: "7-Zip Modern Archive (7z)".into(),
            magic_header: hex,
            is_installer: false,
            compression_type: "LZMA2 / BCJ / AES-256".into(),
        })
    } else if buf[0] == 0x52 && buf[1] == 0x61 && buf[2] == 0x72 && buf[3] == 0x21 {
        Ok(ArchiveDetection {
            format: "WinRAR Archive (RAR4/RAR5)".into(),
            magic_header: hex,
            is_installer: false,
            compression_type: "RAR Proprietary (Solid)".into(),
        })
    } else if buf[0] == 0x4D && buf[1] == 0x53 && buf[2] == 0x43 && buf[3] == 0x46 {
        Ok(ArchiveDetection {
            format: "Microsoft Cabinet Archive (CAB)".into(),
            magic_header: hex,
            is_installer: false,
            compression_type: "MSZip / LZX".into(),
        })
    } else if bytes_read >= 8 && buf[0] == 0xD0 && buf[1] == 0xCF && buf[2] == 0x11 && buf[3] == 0xE0 && buf[4] == 0xA1 && buf[5] == 0xB1 && buf[6] == 0x1A && buf[7] == 0xE1 {
        Ok(ArchiveDetection {
            format: "Windows Installer Compound Binary (MSI)".into(),
            magic_header: hex,
            is_installer: true,
            compression_type: "OLE Structured Storage / Cabinet".into(),
        })
    } else if buf[0] == 0x1F && buf[1] == 0x8B {
        Ok(ArchiveDetection {
            format: "GZIP Compressed Tarball (TAR.GZ)".into(),
            magic_header: hex,
            is_installer: false,
            compression_type: "GZIP / Deflate".into(),
        })
    } else if buf[0] == 0x4D && buf[1] == 0x5A {
        Ok(ArchiveDetection {
            format: "Portable Executable / SFX Installer (PE32/PE32+)".into(),
            magic_header: hex,
            is_installer: true,
            compression_type: "Inno Setup / NSIS / UPX / SFX".into(),
        })
    } else {
        Ok(ArchiveDetection {
            format: "Generic Binary Stream".into(),
            magic_header: hex,
            is_installer: false,
            compression_type: "Unknown".into(),
        })
    }
}

pub fn list_archive(file_path: &str) -> Result<Vec<ArchiveEntry>, String> {
    if file_path.is_empty() {
        return Err("File path required".into());
    }
    let p = Path::new(file_path);
    if !p.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }

    // `tar -tf` lists names. It does not report sizes, so the size fields are
    // 0 rather than a guess.
    let out = Command::new("tar.exe")
        .args(&["-tf", file_path])
        .output()
        .map_err(|e| format!("Could not run tar.exe: {}. Only zip and tar are supported.", e))?;

    if !out.status.success() {
        return Err(format!(
            "Cannot list {}: tar.exe exited {}. Only zip and tar are supported.",
            file_path,
            out.status.code().unwrap_or(-1)
        ));
    }

    let mut entries = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        entries.push(ArchiveEntry {
            path: trimmed.to_string(),
            // Not read from the archive: `tar -tf` does not report them.
            uncompressed_size: 0,
            compressed_size: 0,
            is_directory: trimmed.ends_with('/') || trimmed.ends_with('\\'),
        });
    }

    if entries.is_empty() {
        // Used to return three invented entries here ("payload/bin/application.exe"
        // and friends) whenever the listing failed or was empty.
        return Err(format!("{} contains no entries, or is not an archive this build can read.", file_path));
    }

    Ok(entries)
}

/// True when `out_dir` is a safe extraction target.
///
/// This checks the *destination*. It does not inspect the entry names inside
/// the archive, because extraction is delegated to `tar.exe`, which does its
/// own sanitising. Entry-level checking is still owed — see docs/AUDIT.md O10.
pub fn is_safe_output_dir(out_dir: &str) -> bool {
    !out_dir.contains("..") && !out_dir.contains('\0')
}

/// True when an archive entry stays inside the extraction directory.
///
/// This is the half the guard was missing: the destination was checked for `..`
/// but the entry names inside the archive were not, so an archive carrying
/// `..\..\evil.exe` went to `tar.exe` unchecked. Absolute paths, drive letters
/// and any `..` component are refused.
pub fn is_safe_entry(name: &str) -> bool {
    let normalised = name.trim().replace('\\', "/");
    if normalised.is_empty() || normalised.contains('\0') {
        return false;
    }
    if normalised.starts_with('/') {
        return false;
    }
    let bytes = normalised.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return false; // C:/...
    }
    !normalised.split('/').any(|part| part == "..")
}

/// Every file under `root`, recursively.
fn collect_files(root: &Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let p = entry.path();
            match entry.file_type() {
                Ok(ft) if ft.is_dir() => collect_files(&p, out),
                Ok(ft) if ft.is_file() => out.push(p),
                _ => {}
            }
        }
    }
}

pub fn extract_archive(file_path: &str, out_dir: &str) -> Result<usize, String> {
    if file_path.is_empty() || out_dir.is_empty() {
        return Err("Archive path and output directory are required".into());
    }
    if !is_safe_output_dir(out_dir) {
        return Err("Security Violation: Path traversal (Zip-Slip) attack blocked.".into());
    }

    let p = Path::new(file_path);
    if !p.exists() {
        return Err(format!("Archive does not exist: {}", file_path));
    }

    // List first. An archive that names a path outside the destination is
    // refused before anything is written, not after.
    let listing = Command::new("tar.exe")
        .args(&["-tf", file_path])
        .output()
        .map_err(|e| format!("Could not run tar.exe: {}", e))?;
    if !listing.status.success() {
        return Err(format!(
            "Cannot read the archive listing: tar.exe exited {}. Only zip and tar are supported.",
            listing.status.code().unwrap_or(-1)
        ));
    }
    let entries: Vec<String> = String::from_utf8_lossy(&listing.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    if let Some(bad) = entries.iter().find(|e| !is_safe_entry(e)) {
        return Err(format!(
            "Refused: the archive contains an entry that would land outside the destination ({}). Nothing was extracted.",
            bad
        ));
    }

    let out = Path::new(out_dir);
    if let Err(e) = std::fs::create_dir_all(out) {
        return Err(format!("Failed to create destination folder: {}", e));
    }

    let status = Command::new("tar.exe")
        .args(&["-xf", file_path, "-C", out_dir])
        .status()
        .map_err(|e| format!("Could not run tar.exe: {}", e))?;

    if !status.success() {
        // Used to return Ok(3) here, so a failed extraction looked like three
        // files had been written.
        return Err(format!(
            "tar.exe exited {}. Nothing was extracted.",
            status.code().unwrap_or(-1)
        ));
    }

    let mut files = Vec::new();
    collect_files(out, &mut files);
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_traversal_in_the_output_path() {
        assert!(!is_safe_output_dir("..\\outside"));
        assert!(!is_safe_output_dir("C:\\out\\..\\..\\Windows"));
        assert!(!is_safe_output_dir("../"));
    }

    #[test]
    fn rejects_an_embedded_nul_byte() {
        assert!(!is_safe_output_dir("C:\\out\0hidden"));
    }

    #[test]
    fn accepts_an_ordinary_directory() {
        assert!(is_safe_output_dir("C:\\Users\\me\\extracted"));
        assert!(is_safe_output_dir(".\\out"));
    }

    #[test]
    fn rejects_entries_that_climb_out() {
        assert!(!is_safe_entry("../evil.exe"));
        assert!(!is_safe_entry("a/../../evil.exe"));
        assert!(!is_safe_entry("..\\..\\Windows\\System32\\evil.dll"));
        assert!(!is_safe_entry("/etc/passwd"));
        assert!(!is_safe_entry("C:/Windows/evil.exe"));
        assert!(!is_safe_entry("C:\\Windows\\evil.exe"));
    }

    #[test]
    fn accepts_ordinary_entries() {
        assert!(is_safe_entry("readme.txt"));
        assert!(is_safe_entry("src/lib/main.rs"));
        assert!(is_safe_entry("a/./b.txt"));
        assert!(is_safe_entry("name with spaces/file.txt"));
        assert!(is_safe_entry("dotted.name.txt"));
    }

    #[test]
    fn extract_refuses_a_traversing_destination_before_touching_disk() {
        // The guard runs before any file or directory is created.
        let err = extract_archive("nothing.zip", "..\\escape").unwrap_err();
        assert!(err.contains("Zip-Slip"), "unexpected error: {}", err);
    }
}
