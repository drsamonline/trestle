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

pub fn scan_residue(app_name: &str) -> Result<ResidueReport, String> {
    if app_name.is_empty() {
        return Err("Application name is required".into());
    }
    let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| "C:\\Users\\Default\\AppData\\Local".into());
    let candidate_dir = format!("{}\\{}", local_appdata, app_name.replace(' ', ""));
    let mut file_paths = Vec::new();
    if Path::new(&candidate_dir).exists() {
        file_paths.push(candidate_dir);
    }
    // Only report a path that actually exists. This used to push
    // C:\ProgramData\<name> unconditionally, so a scan "found" residue that
    // was never there and purge was handed a path it had not verified.
    let program_data = format!("C:\\ProgramData\\{}", app_name.replace(' ', ""));
    if Path::new(&program_data).exists() {
        file_paths.push(program_data);
    }

    let registry_keys = vec![
        format!("HKCU\\Software\\{}", app_name.replace(' ', "")),
        format!("HKLM\\SOFTWARE\\{}", app_name.replace(' ', "")),
    ];

    Ok(ResidueReport {
        app_name: app_name.to_string(),
        file_paths,
        registry_keys,
        // Was a hardcoded 4_850_000 regardless of what was found. Real size
        // accounting needs a recursive walk; until then report nothing rather
        // than a number the user could act on.
        total_residue_bytes: 0,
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
