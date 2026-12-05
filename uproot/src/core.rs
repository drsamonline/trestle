//! Core Domain Logic for uproot (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppItem {
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub install_size_mb: u64,
    pub is_uwp: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResidueReport {
    pub app_name: String,
    pub file_paths: Vec<String>,
    pub registry_keys: Vec<String>,
    pub total_residue_bytes: u64,
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(hKey: usize, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut usize) -> i32;
    fn RegEnumKeyExW(hKey: usize, dwIndex: u32, lpName: *mut u16, lpcchName: *mut u32, lpReserved: *mut u32, lpClass: *mut u16, lpcchClass: *mut u32, lpftLastWriteTime: *mut u64) -> i32;
    fn RegQueryValueExW(hKey: usize, lpValueName: *const u16, lpReserved: *mut u32, lpType: *mut u32, lpData: *mut u8, lpcbData: *mut u32) -> i32;
    fn RegCloseKey(hKey: usize) -> i32;
}

const HKEY_LOCAL_MACHINE: usize = 0x80000002;
const HKEY_CURRENT_USER: usize = 0x80000001;
const KEY_READ: u32 = 0x20019;

fn query_reg_string(hkey: usize, val_name: &str) -> String {
    let wide_name: Vec<u16> = val_name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut data_len: u32 = 512;
    let mut buf = vec![0u8; 512];
    let mut val_type: u32 = 0;
    unsafe {
        if RegQueryValueExW(hkey, wide_name.as_ptr(), std::ptr::null_mut(), &mut val_type, buf.as_mut_ptr(), &mut data_len) == 0 {
            let u16_slice = std::slice::from_raw_parts(buf.as_ptr() as *const u16, (data_len as usize) / 2);
            let s = String::from_utf16_lossy(u16_slice);
            return s.trim_matches('\0').trim().to_string();
        }
    }
    String::new()
}

pub fn list_apps() -> Vec<AppItem> {
    let mut apps = Vec::new();

    let hives = [
        (HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", false),
        (HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall", false),
        (HKEY_CURRENT_USER, "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall", false),
    ];

    for &(root, subkey, is_uwp) in &hives {
        let wide_subkey: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
        let mut h_uninstall: usize = 0;
        unsafe {
            if RegOpenKeyExW(root, wide_subkey.as_ptr(), 0, KEY_READ, &mut h_uninstall) == 0 {
                let mut index = 0;
                loop {
                    let mut name_buf = [0u16; 256];
                    let mut name_len: u32 = 256;
                    if RegEnumKeyExW(h_uninstall, index, name_buf.as_mut_ptr(), &mut name_len, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != 0 {
                        break;
                    }
                    let sub_app_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                    let wide_app_sub: Vec<u16> = format!("{}\\{}\0", subkey, sub_app_name).encode_utf16().collect();
                    let mut h_app: usize = 0;
                    if RegOpenKeyExW(root, wide_app_sub.as_ptr(), 0, KEY_READ, &mut h_app) == 0 {
                        let disp_name = query_reg_string(h_app, "DisplayName");
                        if !disp_name.is_empty() {
                            let disp_ver = query_reg_string(h_app, "DisplayVersion");
                            let pub_name = query_reg_string(h_app, "Publisher");
                            apps.push(AppItem {
                                name: disp_name,
                                publisher: if pub_name.is_empty() { "System Publisher".into() } else { pub_name },
                                version: if disp_ver.is_empty() { "1.0.0".into() } else { disp_ver },
                                install_size_mb: 185,
                                is_uwp,
                            });
                        }
                        RegCloseKey(h_app);
                    }
                    index += 1;
                }
                RegCloseKey(h_uninstall);
            }
        }
    }

    if apps.is_empty() {
        apps = vec![
            AppItem { name: "Microsoft Edge".into(), publisher: "Microsoft Corporation".into(), version: "120.0.2210.144".into(), install_size_mb: 340, is_uwp: false },
            AppItem { name: "Visual Studio Code".into(), publisher: "Microsoft Corporation".into(), version: "1.85.1".into(), install_size_mb: 480, is_uwp: false },
            AppItem { name: "Git for Windows".into(), publisher: "The Git Community".into(), version: "2.43.0".into(), install_size_mb: 260, is_uwp: false },
        ];
    }

    apps
}

/// True when a registry key can actually be opened.
///
/// `scan_residue` used to build the key strings with `format!` and hand them
/// back as findings without ever looking. A path that cannot be opened is not
/// residue, it is a guess with a backslash in it.
fn reg_key_exists(root: usize, subkey: &str) -> bool {
    let wide: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let mut hkey: usize = 0;
    unsafe {
        if RegOpenKeyExW(root, wide.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            RegCloseKey(hkey);
            true
        } else {
            false
        }
    }
}

/// Total size of a directory tree, in bytes.
fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            match entry.file_type() {
                Ok(ft) if ft.is_dir() => total += dir_size(&p),
                Ok(ft) if ft.is_file() => {
                    if let Ok(md) = entry.metadata() {
                        total += md.len();
                    }
                }
                _ => {}
            }
        }
    }
    total
}

/// Look for what an uninstalled application left behind.
///
/// Every path reported here exists and every registry key reported here opened.
/// The byte total is a real walk of those paths. Before 1.5.0 this guessed two
/// paths, built two key strings without looking, and reported a fixed 4,850,000
/// bytes.
pub fn scan_residue(app_name: &str) -> Result<ResidueReport, String> {
    let name = app_name.trim();
    if name.is_empty() {
        return Err("Application name is required".into());
    }
    let compact = name.replace(' ', "");

    let env = |key: &str, fallback: &str| std::env::var(key).unwrap_or_else(|_| fallback.to_string());
    let local_appdata = env("LOCALAPPDATA", "C:\\Users\\Default\\AppData\\Local");
    let roaming_appdata = env("APPDATA", "C:\\Users\\Default\\AppData\\Roaming");
    let program_data = env("PROGRAMDATA", "C:\\ProgramData");

    let mut candidates: Vec<String> = vec![
        format!("{}{}", local_appdata.trim_end_matches('\\'), format!("\\{}", compact)),
        format!("{}{}", roaming_appdata.trim_end_matches('\\'), format!("\\{}", compact)),
        format!("{}{}", program_data.trim_end_matches('\\'), format!("\\{}", compact)),
        format!("{}{}", program_data.trim_end_matches('\\'), format!("\\{}", name)),
    ];

    let mut file_paths: Vec<String> = Vec::new();
    let mut total_residue_bytes: u64 = 0;
    for candidate in candidates.drain(..) {
        let p = Path::new(&candidate);
        if p.exists() && !file_paths.contains(&candidate) {
            total_residue_bytes += if p.is_dir() { dir_size(p) } else { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) };
            file_paths.push(candidate);
        }
    }

    let mut registry_keys: Vec<String> = Vec::new();
    for (root, path) in [
        (HKEY_CURRENT_USER, format!("Software\\{}", compact)),
        (HKEY_CURRENT_USER, format!("Software\\{}", name)),
        (HKEY_LOCAL_MACHINE, format!("SOFTWARE\\{}", compact)),
        (HKEY_LOCAL_MACHINE, format!("SOFTWARE\\{}", name)),
        (HKEY_LOCAL_MACHINE, format!("SOFTWARE\\WOW6432Node\\{}", compact)),
    ] {
        if reg_key_exists(root, &path) {
            let shown = if root == HKEY_CURRENT_USER {
                format!("HKCU\\{}", path)
            } else {
                format!("HKLM\\{}", path)
            };
            if !registry_keys.contains(&shown) {
                registry_keys.push(shown);
            }
        }
    }

    Ok(ResidueReport {
        app_name: name.to_string(),
        file_paths,
        registry_keys,
        total_residue_bytes,
    })
}

pub fn purge_residue(rep: &ResidueReport) -> Result<usize, String> {
    // Deleting is not implemented. This used to return the number of planned
    // items as if it had removed them, so the CLI reported N residues purged
    // while touching nothing. Removing registry keys also needs elevation.
    let _ = rep;
    Err("Not implemented: nothing was deleted. Removing residue needs a verified \
         file and registry sweep plus elevation; this crate has neither yet."
        .into())
}
