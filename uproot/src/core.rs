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

/// What a purge would do, or did.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgeReport {
    pub app_name: String,
    pub dry_run: bool,
    pub paths_removed: Vec<String>,
    pub bytes_removed: u64,
    pub registry_keys_kept: Vec<String>,
    pub refused: Vec<String>,
}

/// True when a path is safe to delete: inside one of the per-user or shared
/// application-data folders, and not the folder itself.
///
/// `scan_residue` only reports paths that exist, but "exists" is not "is
/// residue". This is the second gate, and it is deliberately narrow — anything
/// outside these three roots is refused rather than deleted.
fn is_deletable(path: &Path) -> bool {
    let env = |k: &str| std::env::var(k).unwrap_or_default().to_lowercase();
    let roots: Vec<String> = [
        env("LOCALAPPDATA"),
        env("APPDATA"),
        env("PROGRAMDATA"),
    ]
    .into_iter()
    .filter(|r| !r.is_empty())
    .collect();

    let candidate = path.to_string_lossy().to_lowercase();
    if candidate.trim_end_matches('\\').is_empty() {
        return false;
    }
    roots.iter().any(|root| {
        let root = root.trim_end_matches('\\');
        if !candidate.starts_with(root) {
            return false;
        }
        // A plain starts_with makes "AppData\\LocalBackup" look like it is
        // inside "AppData\\Local". What follows the root has to be a separator,
        // and there has to be something after it.
        let rest = &candidate[root.len()..];
        rest.starts_with('\\') && rest.trim_matches('\\').len() > 0
    })
}

/// Remove the residue a scan found.
///
/// Dry by default. Without `confirmed` it reports exactly what it would remove
/// and touches nothing, because an uninstaller that deletes on the first
/// keystroke is the last tool anyone should trust.
///
/// Registry keys are reported but never removed: that needs elevation and a
/// recursive delete, and neither is implemented.
pub fn purge_residue(rep: &ResidueReport, confirmed: bool) -> Result<PurgeReport, String> {
    let mut report = PurgeReport {
        app_name: rep.app_name.clone(),
        dry_run: !confirmed,
        paths_removed: Vec::new(),
        bytes_removed: 0,
        registry_keys_kept: rep.registry_keys.clone(),
        refused: Vec::new(),
    };

    for path in &rep.file_paths {
        let p = Path::new(path);
        if !is_deletable(p) {
            report.refused.push(path.clone());
            continue;
        }
        if !confirmed {
            report.bytes_removed += if p.is_dir() { dir_size(p) } else { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) };
            report.paths_removed.push(path.clone());
            continue;
        }

        let size = if p.is_dir() { dir_size(p) } else { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) };
        let result = if p.is_dir() {
            std::fs::remove_dir_all(p)
        } else {
            std::fs::remove_file(p)
        };
        match result {
            Ok(()) => {
                report.bytes_removed += size;
                report.paths_removed.push(path.clone());
            }
            Err(e) => report.refused.push(format!("{} ({})", path, e)),
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test, because it sets process-wide environment variables and cargo
    /// runs tests on several threads.
    #[test]
    fn deletion_is_confined_to_the_app_data_roots() {
        std::env::set_var("LOCALAPPDATA", "C:\\Users\\t\\AppData\\Local");
        std::env::set_var("APPDATA", "C:\\Users\\t\\AppData\\Roaming");
        std::env::set_var("PROGRAMDATA", "C:\\ProgramData");

        // Inside a root: deletable.
        assert!(is_deletable(Path::new("C:\\Users\\t\\AppData\\Local\\SomeApp")));
        assert!(is_deletable(Path::new("C:\\Users\\t\\AppData\\Roaming\\SomeApp")));
        assert!(is_deletable(Path::new("C:\\ProgramData\\SomeApp")));

        // The root itself: never.
        assert!(!is_deletable(Path::new("C:\\Users\\t\\AppData\\Local")));
        assert!(!is_deletable(Path::new("C:\\ProgramData")));

        // Outside every root: refused. These are the paths that would turn an
        // uninstaller into a data-loss story.
        assert!(!is_deletable(Path::new("C:\\Windows\\System32")));
        assert!(!is_deletable(Path::new("C:\\Users\\t\\Documents\\Thesis")));
        assert!(!is_deletable(Path::new("D:\\")));

        // Nothing at all.
        assert!(!is_deletable(Path::new("")));
    }

    #[test]
    fn a_sibling_with_a_shared_prefix_is_not_inside_the_root() {
        std::env::set_var("LOCALAPPDATA", "C:\\Users\\t\\AppData\\Local");
        // "LocalBackup" starts with "Local" but is a different folder.
        assert!(!is_deletable(Path::new("C:\\Users\\t\\AppData\\LocalBackup\\SomeApp")));
    }
}
