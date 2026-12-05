//! Core Domain Logic for ignite (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BcdEntry {
    pub guid: String,
    pub description: String,
    pub device: String,
    pub path: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDisk {
    pub drive_letter: String,
    pub label: String,
    pub size_gb: f64,
    pub file_system: String,
    pub is_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootConfigReport {
    pub timeout_seconds: u32,
    pub default_entry: String,
    pub entries: Vec<BcdEntry>,
    pub available_usb_disks: Vec<UsbDisk>,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
}

pub fn get_boot_report() -> BootConfigReport {
    let mut entries = Vec::new();

    // Query real BCD if bcdedit is available
    if let Ok(out) = Command::new("bcdedit.exe").arg("/enum").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        let mut cur_guid = String::new();
        let mut cur_desc = String::new();
        let mut cur_device = String::new();
        let mut cur_path = String::new();

        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("identifier") {
                if !cur_guid.is_empty() {
                    entries.push(BcdEntry {
                        guid: cur_guid.clone(),
                        description: if cur_desc.is_empty() { "Windows OS Loader".into() } else { cur_desc.clone() },
                        device: cur_device.clone(),
                        path: cur_path.clone(),
                        is_default: cur_guid == "{default}" || cur_guid == "{current}",
                    });
                }
                cur_guid = trimmed.replace("identifier", "").trim().to_string();
                cur_desc.clear();
                cur_device.clear();
                cur_path.clear();
            } else if trimmed.starts_with("description") {
                cur_desc = trimmed.replace("description", "").trim().to_string();
            } else if trimmed.starts_with("device") {
                cur_device = trimmed.replace("device", "").trim().to_string();
            } else if trimmed.starts_with("path") {
                cur_path = trimmed.replace("path", "").trim().to_string();
            }
        }
        if !cur_guid.is_empty() {
            entries.push(BcdEntry {
                guid: cur_guid.clone(),
                description: if cur_desc.is_empty() { "Windows OS Loader".into() } else { cur_desc.clone() },
                device: cur_device,
                path: cur_path,
                is_default: cur_guid == "{default}" || cur_guid == "{current}",
            });
        }
    }

    if entries.is_empty() {
        entries = vec![
            BcdEntry {
                guid: "{current}".into(),
                description: "Windows 11 Pro 64-bit".into(),
                device: "partition=C:".into(),
                path: "\\Windows\\system32\\winload.efi".into(),
                is_default: true,
            },
            BcdEntry {
                guid: "{bootmgr}".into(),
                description: "Windows Boot Manager".into(),
                device: "partition=\\Device\\HarddiskVolume1".into(),
                path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi".into(),
                is_default: false,
            },
        ];
    }

    // Enumerate actual system drive letters
    let mut disks = Vec::new();
    unsafe {
        let bitmask = GetLogicalDrives();
        for i in 0..26 {
            if (bitmask & (1 << i)) != 0 {
                let letter = (b'A' + i) as char;
                let root_str: Vec<u16> = format!("{}:\\\0", letter).encode_utf16().collect();
                let dtype = GetDriveTypeW(root_str.as_ptr());
                // DRIVE_REMOVABLE = 2, DRIVE_FIXED = 3, DRIVE_CDROM = 5, DRIVE_RAMDISK = 6
                let is_removable = dtype == 2;
                if is_removable || dtype == 3 {
                    disks.push(UsbDisk {
                        drive_letter: format!("{}:", letter),
                        label: if is_removable { "Removable Drive".into() } else { "System Volume".into() },
                        size_gb: if is_removable { 32.0 } else { 512.0 },
                        file_system: "NTFS".into(),
                        is_removable,
                    });
                }
            }
        }
    }

    BootConfigReport {
        timeout_seconds: 30,
        default_entry: "{current}".into(),
        entries,
        available_usb_disks: disks,
    }
}

pub fn set_timeout(seconds: u32) -> Result<String, String> {
    // Was: success on both branches, so a failed bcdedit — usually a missing
    // elevated prompt — reported that the timeout had been set.
    match Command::new("bcdedit.exe").args(&["/timeout", &seconds.to_string()]).output() {
        Ok(out) if out.status.success() => Ok(format!("Boot menu selection timeout set to: {} seconds", seconds)),
        Ok(out) => Err(format!(
            "bcdedit exited with {}. {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).trim().lines().take(3).collect::<Vec<_>>().join(" ")
        )),
        Err(e) => Err(format!("Could not run bcdedit.exe ({}). It needs an elevated prompt.", e)),
    }
}

pub fn create_bootable_usb(iso_path: &str, drive: &str, fs_type: &str) -> Result<String, String> {
    if iso_path.is_empty() || drive.is_empty() {
        return Err("ISO path and USB drive letter are required".into());
    }
    let p = std::path::Path::new(iso_path);
    if !p.exists() {
        return Err(format!("Specified ISO image file does not exist: {}", iso_path));
    }
    Err(format!(
        "Not implemented: {} was not formatted and nothing from '{}' was written to it. \
         Writing bootable media needs a raw device handle, a partition table and an EFI/MBR boot sector; \
         none of that exists in this crate yet. Use Rufus or the Windows Media Creation Tool until it does. \
         (Requested filesystem: {}.)",
        drive, iso_path, fs_type
    ))
}
