//! Core Domain Logic for Vanish (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license
#![allow(non_snake_case, dead_code)]

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileKeyFlag {
    None,
    Recurse,
    RemoveSelf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileKeyEntry {
    pub path: String,
    pub pattern: String,
    pub flag: FileKeyFlag,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegKeyEntry {
    pub root: String,
    pub subkey: String,
    pub value_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanerEntry {
    pub id: String,
    pub name: String,
    pub section: String,
    pub warning: Option<String>,
    pub default_enabled: bool,
    pub detect_files: Vec<String>,
    pub detect_keys: Vec<String>,
    pub file_keys: Vec<FileKeyEntry>,
    pub reg_keys: Vec<RegKeyEntry>,
    pub exclude_paths: Vec<String>,
    pub is_custom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanItem {
    pub entry_id: String,
    pub entry_name: String,
    pub section: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub files: Vec<String>,
    pub registry_items: Vec<String>,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    pub total_entries_scanned: usize,
    pub active_entries_count: usize,
    pub total_files_found: usize,
    pub total_bytes_found: u64,
    pub items: Vec<ScanItem>,
    pub scan_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanReport {
    pub total_files_deleted: usize,
    pub total_bytes_reclaimed: u64,
    pub total_registry_deleted: usize,
    pub skipped_locked_count: usize,
    pub deleted_files_sample: Vec<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareSpec {
    pub os_version: String,
    pub cpu_brand: String,
    pub total_ram_mb: u64,
    pub free_ram_mb: u64,
    pub gpu_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieItem {
    pub browser: String,
    pub domain: String,
    pub is_whitelisted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanHistoryItem {
    pub timestamp: String,
    pub files_deleted: usize,
    pub bytes_reclaimed: u64,
    pub entries_cleaned: usize,
}

// Win32 Registry FFI
const HKEY_LOCAL_MACHINE: usize = 0x80000002;
const HKEY_CURRENT_USER: usize = 0x80000001;
const KEY_READ: u32 = 0x20019;
const KEY_WRITE: u32 = 0x20006;
const REG_SZ: u32 = 1;

#[repr(C)]
struct MEMORYSTATUSEX {
    dwLength: u32,
    dwMemoryLoad: u32,
    ullTotalPhys: u64,
    ullAvailPhys: u64,
    ullTotalPageFile: u64,
    ullAvailPageFile: u64,
    ullTotalVirtual: u64,
    ullAvailVirtual: u64,
    ullAvailExtendedVirtual: u64,
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(hKey: usize, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut usize) -> i32;
    fn RegQueryValueExW(hKey: usize, lpValueName: *const u16, lpReserved: *mut u32, lpType: *mut u32, lpData: *mut u8, lpcbData: *mut u32) -> i32;
    fn RegDeleteValueW(hKey: usize, lpValueName: *const u16) -> i32;
    fn RegDeleteKeyW(hKey: usize, lpSubKey: *const u16) -> i32;
    fn RegCloseKey(hKey: usize) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn read_reg_string(root: usize, subkey: &str, value_name: &str) -> Option<String> {
    let wide_sub = to_wide(subkey);
    let wide_val = to_wide(value_name);
    let mut hkey: usize = 0;
    unsafe {
        if RegOpenKeyExW(root, wide_sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            let mut buf = [0u16; 512];
            let mut val_type: u32 = 0;
            let mut size: u32 = (buf.len() * 2) as u32;
            let status = RegQueryValueExW(
                hkey, wide_val.as_ptr(), std::ptr::null_mut(),
                &mut val_type, buf.as_mut_ptr() as *mut u8, &mut size,
            );
            RegCloseKey(hkey);
            if status == 0 && (val_type == REG_SZ || val_type == 2) {
                let len = (size as usize) / 2;
                let slice = if len > 0 && buf[len - 1] == 0 { &buf[..len - 1] } else { &buf[..len] };
                return Some(String::from_utf16_lossy(slice));
            }
        }
    }
    None
}

pub fn delete_reg_value(root: usize, subkey: &str, value_name: &str) -> bool {
    let wide_sub = to_wide(subkey);
    let wide_val = to_wide(value_name);
    let mut hkey: usize = 0;
    unsafe {
        if RegOpenKeyExW(root, wide_sub.as_ptr(), 0, KEY_WRITE, &mut hkey) == 0 {
            let status = RegDeleteValueW(hkey, wide_val.as_ptr());
            RegCloseKey(hkey);
            return status == 0;
        }
    }
    false
}

/// Query real hardware specifications for the top banner
pub fn get_hardware_specs() -> HardwareSpec {
    let mut total_ram = 0;
    let mut free_ram = 0;
    unsafe {
        let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
        mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut mem) != 0 {
            total_ram = mem.ullTotalPhys / (1024 * 1024);
            free_ram = mem.ullAvailPhys / (1024 * 1024);
        }
    }

    let cpu = read_reg_string(
        HKEY_LOCAL_MACHINE,
        "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0",
        "ProcessorNameString",
    ).unwrap_or_else(|| "x86_64 Multi-Core Processor".into());

    let os_prod = read_reg_string(
        HKEY_LOCAL_MACHINE,
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "ProductName",
    ).unwrap_or_else(|| "Windows 10 / 11".into());

    let os_build = read_reg_string(
        HKEY_LOCAL_MACHINE,
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "CurrentBuild",
    ).unwrap_or_else(|| "19045".into());

    let gpu = read_reg_string(
        HKEY_LOCAL_MACHINE,
        "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000",
        "DriverDesc",
    ).unwrap_or_else(|| "DirectX Display Adapter".into());

    HardwareSpec {
        os_version: format!("{} (Build {})", os_prod.trim(), os_build.trim()),
        cpu_brand: cpu.trim().to_string(),
        total_ram_mb: total_ram,
        free_ram_mb: free_ram,
        gpu_name: gpu.trim().to_string(),
    }
}

/// Expand environment variables and standard Winapp2 paths
pub fn expand_path_variables(input: &str) -> String {
    let mut result = input.to_string();

    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let prog_files = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
    let prog_files_x86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".into());
    let prog_data = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
    let user_prof = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
    let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| format!("{}\\AppData\\Local", user_prof));
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| format!("{}\\AppData\\Roaming", user_prof));
    let temp = std::env::var("TEMP").unwrap_or_else(|_| format!("{}\\Temp", local_appdata));
    let common_prog = std::env::var("CommonProgramFiles").unwrap_or_else(|_| format!("{}\\Common Files", prog_files));

    let vars = [
        ("%SystemRoot%", sys_root.as_str()),
        ("%SystemDrive%", sys_drive.as_str()),
        ("%ProgramFiles(x86)%", prog_files_x86.as_str()),
        ("%ProgramFiles%", prog_files.as_str()),
        ("%ProgramData%", prog_data.as_str()),
        ("%AllUsersProfile%", prog_data.as_str()),
        ("%UserProfile%", user_prof.as_str()),
        ("%LocalAppData%", local_appdata.as_str()),
        ("%AppData%", appdata.as_str()),
        ("%Temp%", temp.as_str()),
        ("%Tmp%", temp.as_str()),
        ("%CommonProgramFiles%", common_prog.as_str()),
    ];

    for (k, v) in vars {
        let needle_lower = k.to_lowercase();
        while let Some(pos) = result.to_lowercase().find(&needle_lower) {
            result.replace_range(pos..pos + k.len(), v);
        }
    }

    result
}

/// Simple glob matching for patterns like `*.tmp`, `thumbcache_*.db`, `*.*`, etc.
pub fn matches_pattern(filename: &str, pattern: &str) -> bool {
    let f_lower = filename.to_lowercase();
    let p_lower = pattern.trim().to_lowercase();

    if p_lower == "*" || p_lower == "*.*" {
        return true;
    }

    if p_lower.contains(';') {
        return p_lower.split(';').any(|sub| matches_pattern(&f_lower, sub.trim()));
    }

    if p_lower.starts_with('*') && p_lower.ends_with('*') && p_lower.len() > 2 {
        let middle = &p_lower[1..p_lower.len() - 1];
        return f_lower.contains(middle);
    }

    if p_lower.starts_with('*') {
        let suffix = &p_lower[1..];
        return f_lower.ends_with(suffix);
    }

    if p_lower.ends_with('*') {
        let prefix = &p_lower[..p_lower.len() - 1];
        return f_lower.starts_with(prefix);
    }

    if let Some(star_pos) = p_lower.find('*') {
        let prefix = &p_lower[..star_pos];
        let suffix = &p_lower[star_pos + 1..];
        return f_lower.starts_with(prefix) && f_lower.ends_with(suffix);
    }

    f_lower == p_lower
}

/// Resolves path segments containing `*` or `?` by enumerating filesystem
pub fn resolve_wildcard_dir(expanded_path: &str) -> Vec<PathBuf> {
    let clean = expanded_path.trim_end_matches('\\').trim_end_matches('/');
    let path = Path::new(clean);

    let mut current_paths = vec![PathBuf::new()];

    for component in path.components() {
        let comp_str = component.as_os_str().to_string_lossy();
        if comp_str.contains('*') || comp_str.contains('?') {
            let mut next_paths = Vec::new();
            for parent in current_paths {
                if let Ok(entries) = fs::read_dir(&parent) {
                    for entry in entries.flatten() {
                        if let Ok(file_type) = entry.file_type() {
                            if file_type.is_dir() {
                                let name = entry.file_name().to_string_lossy().to_string();
                                if matches_pattern(&name, &comp_str) {
                                    next_paths.push(entry.path());
                                }
                            }
                        }
                    }
                }
            }
            current_paths = next_paths;
        } else {
            for p in &mut current_paths {
                p.push(component);
            }
        }
    }

    current_paths.into_iter().filter(|p| p.exists() && p.is_dir()).collect()
}

/// CleanGuard safety boundary: Prevents deleting critical operating system directories
pub fn is_safe_to_delete(path: &Path) -> bool {
    let p_str = path.to_string_lossy().to_lowercase();

    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase();
    let user_prof = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into()).to_lowercase();

    // Dangerous roots
    let forbidden = [
        format!("{}\\system32", sys_root),
        format!("{}\\syswow64", sys_root),
        format!("{}\\system", sys_root),
        format!("{}\\boot", sys_root),
        format!("{}\\explorer.exe", sys_root),
        format!("{}\\regedit.exe", sys_root),
        user_prof.clone(),
        format!("{}\\desktop", user_prof),
        format!("{}\\documents", user_prof),
        format!("{}\\ntuser.dat", user_prof),
        "c:\\windows".into(),
        "c:\\program files".into(),
        "c:\\program files (x86)".into(),
        "c:\\".into(),
        "d:\\".into(),
    ];

    for f in &forbidden {
        if p_str == *f || p_str == format!("{}\\", f) {
            return false;
        }
    }

    true
}

/// Check if an entry's application is detected on this system
pub fn is_entry_detected(entry: &CleanerEntry) -> bool {
    if entry.detect_files.is_empty() && entry.detect_keys.is_empty() {
        return true;
    }

    for df in &entry.detect_files {
        let expanded = expand_path_variables(df);
        if expanded.contains('*') {
            if !resolve_wildcard_dir(&expanded).is_empty() {
                return true;
            }
        } else {
            let p = Path::new(&expanded);
            if p.exists() {
                return true;
            }
        }
    }

    for dk in &entry.detect_keys {
        if let Some((root, subkey)) = parse_reg_root_subkey(dk) {
            let wide_sub = to_wide(subkey);
            let mut hkey: usize = 0;
            unsafe {
                if RegOpenKeyExW(root, wide_sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
                    RegCloseKey(hkey);
                    return true;
                }
            }
        }
    }

    false
}

fn parse_reg_root_subkey(full_key: &str) -> Option<(usize, &str)> {
    let clean = full_key.trim();
    if clean.starts_with("HKCU\\") {
        Some((HKEY_CURRENT_USER, &clean[5..]))
    } else if clean.starts_with("HKEY_CURRENT_USER\\") {
        Some((HKEY_CURRENT_USER, &clean[18..]))
    } else if clean.starts_with("HKLM\\") {
        Some((HKEY_LOCAL_MACHINE, &clean[5..]))
    } else if clean.starts_with("HKEY_LOCAL_MACHINE\\") {
        Some((HKEY_LOCAL_MACHINE, &clean[19..]))
    } else {
        None
    }
}

/// Scan a directory recursively or flat for matching files
fn scan_directory(dir: &Path, pattern: &str, recurse: bool, out_files: &mut Vec<String>, total_bytes: &mut u64) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(ft) = entry.file_type() {
                let p = entry.path();
                if ft.is_file() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if matches_pattern(&name, pattern) {
                        if let Ok(meta) = entry.metadata() {
                            *total_bytes += meta.len();
                        }
                        out_files.push(p.to_string_lossy().to_string());
                    }
                } else if ft.is_dir() && recurse {
                    scan_directory(&p, pattern, true, out_files, total_bytes);
                }
            }
        }
    }
}

/// Scan a single cleaner entry
pub fn scan_entry(entry: &CleanerEntry, exclusions: &[String]) -> ScanItem {
    let mut files = Vec::new();
    let mut total_bytes = 0u64;
    let mut reg_items = Vec::new();

    let excl_set: HashSet<String> = exclusions.iter().map(|e| e.to_lowercase()).collect();

    for fk in &entry.file_keys {
        let expanded = expand_path_variables(&fk.path);
        let dirs = if expanded.contains('*') {
            resolve_wildcard_dir(&expanded)
        } else {
            let p = PathBuf::from(&expanded);
            if p.exists() && p.is_dir() { vec![p] } else { Vec::new() }
        };

        let recurse = fk.flag == FileKeyFlag::Recurse || fk.flag == FileKeyFlag::RemoveSelf;

        for d in dirs {
            let mut matched = Vec::new();
            scan_directory(&d, &fk.pattern, recurse, &mut matched, &mut total_bytes);

            for f in matched {
                let f_lower = f.to_lowercase();
                if !excl_set.iter().any(|ex| f_lower.contains(ex)) {
                    if is_safe_to_delete(Path::new(&f)) {
                        files.push(f);
                    }
                }
            }
        }
    }

    for rk in &entry.reg_keys {
        if let Some((root, subkey)) = parse_reg_root_subkey(&rk.root) {
            let full_sub = if rk.subkey.is_empty() { subkey.to_string() } else { format!("{}\\{}", subkey, rk.subkey) };
            if let Some(val_name) = &rk.value_name {
                let wide_sub = to_wide(&full_sub);
                let wide_val = to_wide(val_name);
                let mut hkey: usize = 0;
                unsafe {
                    if RegOpenKeyExW(root, wide_sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
                        let mut val_type: u32 = 0;
                        let mut size: u32 = 0;
                        if RegQueryValueExW(hkey, wide_val.as_ptr(), std::ptr::null_mut(), &mut val_type, std::ptr::null_mut(), &mut size) == 0 {
                            reg_items.push(format!("{}\\{}|{}", rk.root, rk.subkey, val_name));
                        }
                        RegCloseKey(hkey);
                    }
                }
            } else {
                let wide_sub = to_wide(&full_sub);
                let mut hkey: usize = 0;
                unsafe {
                    if RegOpenKeyExW(root, wide_sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
                        reg_items.push(format!("{}\\{}", rk.root, rk.subkey));
                        RegCloseKey(hkey);
                    }
                }
            }
        }
    }

    let count = files.len();
    ScanItem {
        entry_id: entry.id.clone(),
        entry_name: entry.name.clone(),
        section: entry.section.clone(),
        file_count: count,
        total_bytes,
        files,
        registry_items: reg_items,
        warning: entry.warning.clone(),
    }
}

/// Analyze all active/detected entries
pub fn analyze_all(entries: &[CleanerEntry], exclusions: &[String]) -> ScanReport {
    let start = Instant::now();
    let mut items = Vec::new();
    let mut total_files = 0;
    let mut total_bytes = 0u64;

    for entry in entries {
        if is_entry_detected(entry) {
            let res = scan_entry(entry, exclusions);
            if res.file_count > 0 || !res.registry_items.is_empty() {
                total_files += res.file_count;
                total_bytes += res.total_bytes;
                items.push(res);
            }
        }
    }

    let active_count = items.len();
    ScanReport {
        total_entries_scanned: entries.len(),
        active_entries_count: active_count,
        total_files_found: total_files,
        total_bytes_found: total_bytes,
        items,
        scan_duration_ms: start.elapsed().as_millis() as u64,
    }
}

/// Perform actual safe deletion based on scan report
pub fn clean_scan_result(scan_report: &ScanReport, exclusions: &[String]) -> CleanReport {
    let start = Instant::now();
    let mut deleted_count = 0;
    let mut bytes_reclaimed = 0u64;
    let mut reg_deleted = 0;
    let mut skipped_count = 0;
    let mut samples = Vec::new();

    let excl_set: HashSet<String> = exclusions.iter().map(|e| e.to_lowercase()).collect();

    for item in &scan_report.items {
        for file in &item.files {
            let f_lower = file.to_lowercase();
            if excl_set.iter().any(|ex| f_lower.contains(ex)) {
                skipped_count += 1;
                continue;
            }

            let path = Path::new(file);
            if is_safe_to_delete(path) {
                if let Ok(meta) = fs::metadata(path) {
                    let len = meta.len();
                    match fs::remove_file(path) {
                        Ok(_) => {
                            deleted_count += 1;
                            bytes_reclaimed += len;
                            if samples.len() < 10 {
                                samples.push(file.clone());
                            }
                        }
                        Err(_) => {
                            skipped_count += 1;
                        }
                    }
                }
            } else {
                skipped_count += 1;
            }
        }

        for reg in &item.registry_items {
            if let Some((path, val)) = reg.split_once('|') {
                if let Some((root, subkey)) = parse_reg_root_subkey(path) {
                    if delete_reg_value(root, subkey, val) {
                        reg_deleted += 1;
                    }
                }
            }
        }
    }

    CleanReport {
        total_files_deleted: deleted_count,
        total_bytes_reclaimed: bytes_reclaimed,
        total_registry_deleted: reg_deleted,
        skipped_locked_count: skipped_count,
        deleted_files_sample: samples,
        duration_ms: start.elapsed().as_millis() as u64,
    }
}

/// Fast streaming parser for Winapp2/Winapp3/Custom INI files
pub fn parse_ini_content(content: &str, is_custom: bool) -> Vec<CleanerEntry> {
    let mut entries = Vec::new();

    let mut current_id: Option<String> = None;
    let mut current_name: Option<String> = None;
    let mut current_section: String = "Applications".into();
    let mut current_warning: Option<String> = None;
    let mut current_default: bool = true;
    let mut detect_files = Vec::new();
    let mut detect_keys = Vec::new();
    let mut file_keys = Vec::new();
    let mut reg_keys = Vec::new();
    let mut exclude_keys = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }

        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if let Some(name) = current_name.take() {
                entries.push(CleanerEntry {
                    id: current_id.unwrap_or_else(|| name.clone()),
                    name,
                    section: current_section.clone(),
                    warning: current_warning.take(),
                    default_enabled: current_default,
                    detect_files: std::mem::take(&mut detect_files),
                    detect_keys: std::mem::take(&mut detect_keys),
                    file_keys: std::mem::take(&mut file_keys),
                    reg_keys: std::mem::take(&mut reg_keys),
                    exclude_paths: std::mem::take(&mut exclude_keys),
                    is_custom,
                });
            }

            let raw = &trimmed[1..trimmed.len() - 1].trim();
            current_id = Some(raw.to_string());
            current_name = Some(raw.trim_end_matches('*').trim().to_string());
            current_section = if is_custom { "Custom Rules".into() } else { "Applications".into() };
            current_warning = None;
            current_default = true;
            continue;
        }

        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim();

            if key.eq_ignore_ascii_case("Section") {
                current_section = val.to_string();
            } else if key.eq_ignore_ascii_case("LangSecRef") {
                current_section = match val {
                    "3021" => "Applications",
                    "3022" => "Internet",
                    "3023" => "Multimedia",
                    "3024" => "Utilities",
                    "3025" => "Windows System",
                    "3029" => "Google Chrome",
                    "3030" => "Mozilla Firefox",
                    "3031" => "Microsoft Edge",
                    _ => "System Software",
                }.to_string();
            } else if key.eq_ignore_ascii_case("Warning") {
                current_warning = Some(val.to_string());
            } else if key.eq_ignore_ascii_case("Default") {
                current_default = val.eq_ignore_ascii_case("true") || val == "1";
            } else if key.starts_with("DetectFile") {
                detect_files.push(val.to_string());
            } else if key.starts_with("Detect") {
                detect_keys.push(val.to_string());
            } else if key.starts_with("FileKey") {
                let parts: Vec<&str> = val.split('|').collect();
                if parts.len() >= 2 {
                    let flag = if parts.len() >= 3 {
                        match parts[2].trim().to_uppercase().as_str() {
                            "RECURSE" => FileKeyFlag::Recurse,
                            "REMOVESELF" => FileKeyFlag::RemoveSelf,
                            _ => FileKeyFlag::None,
                        }
                    } else {
                        FileKeyFlag::None
                    };
                    file_keys.push(FileKeyEntry {
                        path: parts[0].trim().to_string(),
                        pattern: parts[1].trim().to_string(),
                        flag,
                    });
                }
            } else if key.starts_with("RegKey") {
                if let Some((root_subkey, val_name)) = val.split_once('|') {
                    if let Some((root, subkey)) = root_subkey.split_once('\\') {
                        reg_keys.push(RegKeyEntry {
                            root: root.trim().to_string(),
                            subkey: subkey.trim().to_string(),
                            value_name: Some(val_name.trim().to_string()),
                        });
                    }
                } else if let Some((root, subkey)) = val.split_once('\\') {
                    reg_keys.push(RegKeyEntry {
                        root: root.trim().to_string(),
                        subkey: subkey.trim().to_string(),
                        value_name: None,
                    });
                }
            } else if key.starts_with("ExcludeKey") {
                let parts: Vec<&str> = val.split('|').collect();
                if parts.len() >= 2 {
                    exclude_keys.push(parts[1].trim().to_string());
                }
            }
        }
    }

    if let Some(name) = current_name.take() {
        entries.push(CleanerEntry {
            id: current_id.unwrap_or_else(|| name.clone()),
            name,
            section: current_section,
            warning: current_warning,
            default_enabled: current_default,
            detect_files,
            detect_keys,
            file_keys,
            reg_keys,
            exclude_paths: exclude_keys,
            is_custom,
        });
    }

    entries
}

/// Comprehensive built-in high-performance cleaning rules
pub fn load_builtin_rules() -> Vec<CleanerEntry> {
    vec![
        // Windows Temporary Files
        CleanerEntry {
            id: "win_temp".into(),
            name: "Windows Temporary Files".into(),
            section: "Windows System".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%Temp%".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%Temp%".into(), pattern: "*.*".into(), flag: FileKeyFlag::Recurse },
                FileKeyEntry { path: "%SystemRoot%\\Temp".into(), pattern: "*.*".into(), flag: FileKeyFlag::Recurse },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Windows Explorer Thumbnail & Icon Cache
        CleanerEntry {
            id: "win_explorer_cache".into(),
            name: "Explorer Thumbnail & Icon Caches".into(),
            section: "Windows System".into(),
            warning: Some("Explorer thumbnails will regenerate on next access".into()),
            default_enabled: true,
            detect_files: vec!["%LocalAppData%\\Microsoft\\Windows\\Explorer".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%LocalAppData%\\Microsoft\\Windows\\Explorer".into(), pattern: "thumbcache_*.db".into(), flag: FileKeyFlag::None },
                FileKeyEntry { path: "%LocalAppData%\\Microsoft\\Windows\\Explorer".into(), pattern: "iconcache_*.db".into(), flag: FileKeyFlag::None },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Windows Error Reporting (WER)
        CleanerEntry {
            id: "win_wer".into(),
            name: "Windows Error Reporting (WER) Logs".into(),
            section: "Windows System".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%ProgramData%\\Microsoft\\Windows\\WER".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%ProgramData%\\Microsoft\\Windows\\WER\\ReportArchive".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%ProgramData%\\Microsoft\\Windows\\WER\\ReportQueue".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Microsoft\\Windows\\WER\\ReportArchive".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Memory & Kernel Crash Dumps
        CleanerEntry {
            id: "win_memory_dumps".into(),
            name: "Memory & BSOD Crash Dumps".into(),
            section: "Windows System".into(),
            warning: Some("Removes crash dumps used for debugging".into()),
            default_enabled: true,
            detect_files: vec!["%SystemRoot%\\Minidump".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%SystemRoot%".into(), pattern: "MEMORY.DMP".into(), flag: FileKeyFlag::None },
                FileKeyEntry { path: "%SystemRoot%\\Minidump".into(), pattern: "*.dmp".into(), flag: FileKeyFlag::Recurse },
                FileKeyEntry { path: "%LocalAppData%\\CrashDumps".into(), pattern: "*.dmp".into(), flag: FileKeyFlag::Recurse },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Prefetch Folder
        CleanerEntry {
            id: "win_prefetch".into(),
            name: "Windows Prefetch Cache".into(),
            section: "Deep Scan".into(),
            warning: Some("May cause initial app launch delays until cache rebuilds".into()),
            default_enabled: false,
            detect_files: vec!["%SystemRoot%\\Prefetch".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%SystemRoot%\\Prefetch".into(), pattern: "*.*".into(), flag: FileKeyFlag::None },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // DISM and CBS Component Servicing Logs
        CleanerEntry {
            id: "win_cbs_dism_logs".into(),
            name: "DISM & CBS Servicing Logs".into(),
            section: "Deep Scan".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%SystemRoot%\\Logs\\CBS".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%SystemRoot%\\Logs\\CBS".into(), pattern: "*.log".into(), flag: FileKeyFlag::None },
                FileKeyEntry { path: "%SystemRoot%\\Logs\\DISM".into(), pattern: "*.log".into(), flag: FileKeyFlag::None },
                FileKeyEntry { path: "%SystemRoot%\\Logs\\MoSetup".into(), pattern: "*.log".into(), flag: FileKeyFlag::None },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Delivery Optimization Cache
        CleanerEntry {
            id: "win_delivery_opt".into(),
            name: "Delivery Optimization Cache".into(),
            section: "Windows System".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%SystemRoot%\\ServiceProfiles\\NetworkService\\AppData\\Local\\Microsoft\\Windows\\DeliveryOptimization".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry {
                    path: "%SystemRoot%\\ServiceProfiles\\NetworkService\\AppData\\Local\\Microsoft\\Windows\\DeliveryOptimization\\Cache".into(),
                    pattern: "*.*".into(),
                    flag: FileKeyFlag::Recurse,
                },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Google Chrome Caches
        CleanerEntry {
            id: "chrome_cache".into(),
            name: "Google Chrome Cache & GPU Data".into(),
            section: "Google Chrome".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%LocalAppData%\\Google\\Chrome\\User Data".into()],
            detect_keys: vec!["HKCU\\Software\\Google\\Chrome".into()],
            file_keys: vec![
                FileKeyEntry { path: "%LocalAppData%\\Google\\Chrome\\User Data\\Default\\Cache\\Cache_Data".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Google\\Chrome\\User Data\\Default\\GPUCache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Google\\Chrome\\User Data\\Default\\Code Cache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Google\\Chrome\\User Data\\Crashpad\\reports".into(), pattern: "*.dmp".into(), flag: FileKeyFlag::None },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Microsoft Edge Caches
        CleanerEntry {
            id: "edge_cache".into(),
            name: "Microsoft Edge Cache & Web Data".into(),
            section: "Microsoft Edge".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%LocalAppData%\\Microsoft\\Edge\\User Data".into()],
            detect_keys: vec!["HKCU\\Software\\Microsoft\\Edge".into()],
            file_keys: vec![
                FileKeyEntry { path: "%LocalAppData%\\Microsoft\\Edge\\User Data\\Default\\Cache\\Cache_Data".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Microsoft\\Edge\\User Data\\Default\\GPUCache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Microsoft\\Edge\\User Data\\Default\\Code Cache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Mozilla Firefox Caches
        CleanerEntry {
            id: "firefox_cache".into(),
            name: "Mozilla Firefox Caches".into(),
            section: "Mozilla Firefox".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%LocalAppData%\\Mozilla\\Firefox\\Profiles".into()],
            detect_keys: vec!["HKCU\\Software\\Mozilla\\Mozilla Firefox".into()],
            file_keys: vec![
                FileKeyEntry { path: "%LocalAppData%\\Mozilla\\Firefox\\Profiles\\*\\cache2\\entries".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Mozilla\\Firefox\\Profiles\\*\\startupCache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\Mozilla\\Firefox\\Profiles\\*\\thumbnails".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Brave Browser Caches
        CleanerEntry {
            id: "brave_cache".into(),
            name: "Brave Browser Cache & Shaders".into(),
            section: "Internet".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%LocalAppData%\\BraveSoftware\\Brave-Browser\\User Data".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%LocalAppData%\\BraveSoftware\\Brave-Browser\\User Data\\Default\\Cache\\Cache_Data".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%LocalAppData%\\BraveSoftware\\Brave-Browser\\User Data\\Default\\GPUCache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Claude Code Backups & Caches
        CleanerEntry {
            id: "claude_code".into(),
            name: "Claude Code Backups & Debug Logs".into(),
            section: "Claude Code".into(),
            warning: Some("Removes pre-edit snapshot files and CLI debug logs".into()),
            default_enabled: false,
            detect_files: vec!["%UserProfile%\\.claude".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%UserProfile%\\.claude\\backups".into(), pattern: "*".into(), flag: FileKeyFlag::Recurse },
                FileKeyEntry { path: "%UserProfile%\\.claude\\cache".into(), pattern: "*".into(), flag: FileKeyFlag::Recurse },
                FileKeyEntry { path: "%UserProfile%\\.claude\\debug".into(), pattern: "*".into(), flag: FileKeyFlag::Recurse },
                FileKeyEntry { path: "%UserProfile%\\.claude\\logs".into(), pattern: "*".into(), flag: FileKeyFlag::Recurse },
                FileKeyEntry { path: "%UserProfile%\\.claude".into(), pattern: "*.log".into(), flag: FileKeyFlag::None },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: true,
        },

        // Visual Studio Code Caches
        CleanerEntry {
            id: "vscode_cache".into(),
            name: "Visual Studio Code Caches & Crashpad".into(),
            section: "Applications".into(),
            warning: None,
            default_enabled: true,
            detect_files: vec!["%AppData%\\Code".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%AppData%\\Code\\Cache".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%AppData%\\Code\\CachedData".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%AppData%\\Code\\CachedExtensions".into(), pattern: "*.*".into(), flag: FileKeyFlag::RemoveSelf },
                FileKeyEntry { path: "%AppData%\\Code\\logs".into(), pattern: "*.*".into(), flag: FileKeyFlag::Recurse },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },

        // Windows Update Download Cache
        CleanerEntry {
            id: "win_softwaredist".into(),
            name: "Windows Update Download Store".into(),
            section: "Windows System".into(),
            warning: Some("Purges already-downloaded Windows Update installer payloads".into()),
            default_enabled: false,
            detect_files: vec!["%SystemRoot%\\SoftwareDistribution\\Download".into()],
            detect_keys: vec![],
            file_keys: vec![
                FileKeyEntry { path: "%SystemRoot%\\SoftwareDistribution\\Download".into(), pattern: "*.*".into(), flag: FileKeyFlag::Recurse },
            ],
            reg_keys: vec![],
            exclude_paths: vec![],
            is_custom: false,
        },
    ]
}

/// Load an external INI rule file (e.g. Winapp2.ini, Winapp3.ini, Custom/*.ini)
pub fn load_database_file(path: &Path) -> Result<Vec<CleanerEntry>, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read database {}: {}", path.display(), e))?;
    let is_custom = path.to_string_lossy().contains("Custom");
    Ok(parse_ini_content(&content, is_custom))
}

/// Locate rule files across executable directory, working directory, and project fallbacks
pub fn find_database_path(name: &str) -> Option<PathBuf> {
    // 1. Current working directory
    let cwd_path = PathBuf::from(name);
    if cwd_path.exists() {
        return Some(cwd_path);
    }

    // 2. databases/ beside the working directory, then beside the executable
    //    and its parent. `vanish update` writes here.
    let mut roots: Vec<PathBuf> = vec![PathBuf::from("databases")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.join("databases"));
            if let Some(parent) = dir.parent() {
                roots.push(parent.join("databases"));
            }
        }
    }
    for root in roots {
        let p = root.join(name);
        if p.exists() {
            return Some(p);
        }
    }

    // 3. Beside the executable itself, for a portable layout.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(name);
            if p.exists() {
                return Some(p);
            }
        }
    }

    None
}

/// The folder `vanish update` writes into.
///
/// `databases/` beside the executable when there is one, otherwise beside the
/// working directory. Created on demand.
pub fn database_dir() -> Result<PathBuf, String> {
    let root = match std::env::current_exe() {
        Ok(exe) => match exe.parent() {
            Some(dir) => dir.join("databases"),
            None => PathBuf::from("databases"),
        },
        Err(_) => PathBuf::from("databases"),
    };
    std::fs::create_dir_all(&root)
        .map_err(|e| format!("Cannot create {}: {}", root.display(), e))?;
    Ok(root)
}

/// One rule file, as fetched.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseUpdate {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub entries: usize,
    pub source: String,
}

const WINAPP2_URL: &str = "https://raw.githubusercontent.com/MoscaDotTo/Winapp2/master/Winapp2.ini";
const WINAPP3_URL: &str = "https://raw.githubusercontent.com/MoscaDotTo/Winapp2/master/Winapp3/Winapp3.ini";
const WINAPP_SOURCE: &str = "github.com/MoscaDotTo/Winapp2";

/// Fetch the newest cleaner rule set from the project that maintains it.
///
/// The files are not shipped with this build: Winapp2.ini is CC-BY-SA-4.0, and
/// Winapp3.ini asks that you contact its maintainers before redistributing it.
/// Downloading them for your own machine is what the licence allows, so that is
/// what this does. Nothing is written until the download looks like the real
/// file — a proxy error page or a redirect is rejected rather than saved over a
/// working database.
///
/// `include_aggressive` adds Winapp3.ini, whose own header calls its entries
/// dangerous.
pub fn update_databases(include_aggressive: bool) -> Result<Vec<DatabaseUpdate>, String> {
    let dir = database_dir()?;
    let mut wanted: Vec<(&str, &str)> = vec![("Winapp2.ini", WINAPP2_URL)];
    if include_aggressive {
        wanted.push(("Winapp3.ini", WINAPP3_URL));
    }

    let mut done = Vec::new();
    for (name, url) in wanted {
        let target = dir.join(name);
        let staging = dir.join(format!("{}.download", name));

        download_with_powershell(url, &staging)?;

        let text = fs::read_to_string(&staging).unwrap_or_default();
        // Check the licence header near the top, count sections across the whole
        // file. Counting only the head reported 8 entries for a 4,000-entry set.
        if !text.chars().take(4000).collect::<String>().contains("CC-BY-SA") {
            let _ = fs::remove_file(&staging);
            return Err(format!(
                "{} did not look like the Winapp2 database (no CC-BY-SA header). \
                 Nothing was replaced. Check the network or a proxy in front of it.",
                name
            ));
        }

        let entries = text.lines().filter(|l| l.trim_start().starts_with('[')).count();
        let bytes = fs::metadata(&staging).map(|m| m.len()).unwrap_or(0);

        fs::rename(&staging, &target)
            .map_err(|e| format!("Cannot move the download into place at {}: {}", target.display(), e))?;

        done.push(DatabaseUpdate {
            name: name.to_string(),
            path: target.display().to_string(),
            bytes,
            entries,
            source: WINAPP_SOURCE.to_string(),
        });
    }
    Ok(done)
}

/// Download one URL to `dest`, through PowerShell.
///
/// The workspace has no HTTP client, and adding one would pull a TLS stack into
/// a tool that otherwise has no dependencies. `Invoke-WebRequest` ships with
/// Windows and is already the pattern `purge` and `servant` use for their own
/// shell-outs.
fn download_with_powershell(url: &str, dest: &Path) -> Result<(), String> {
    let script = format!(
        "$ProgressPreference='SilentlyContinue'; \
         [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
         Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing -TimeoutSec 120",
        url,
        dest.display()
    );
    let out = Command::new("powershell.exe")
        .args(&["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .output()
        .map_err(|e| format!("Could not start powershell.exe: {}", e))?;

    if !out.status.success() {
        let _ = fs::remove_file(dest);
        let detail = String::from_utf8_lossy(&out.stderr);
        let line = detail.lines().find(|l| !l.trim().is_empty()).unwrap_or("no detail");
        return Err(format!(
            "Download failed ({}). {} — the rule set lives at {}",
            out.status.code().unwrap_or(-1),
            line.trim(),
            WINAPP_SOURCE
        ));
    }
    Ok(())
}

/// Comprehensive rule loader that collects built-in rules, Winapp2.ini, Winapp3.ini, and Custom/*.ini
pub fn load_all_standard_rules() -> (Vec<CleanerEntry>, Vec<String>) {
    let mut rules = load_builtin_rules();
    let mut loaded_sources = vec!["Built-in Core Rules".to_string()];

    if let Some(path) = find_database_path("Winapp2.ini") {
        if let Ok(entries) = load_database_file(&path) {
            loaded_sources.push(format!("Winapp2.ini ({} rules)", entries.len()));
            rules.extend(entries);
        }
    }

    if let Some(path) = find_database_path("Winapp3.ini") {
        if let Ok(entries) = load_database_file(&path) {
            loaded_sources.push(format!("Winapp3.ini ({} rules)", entries.len()));
            rules.extend(entries);
        }
    }

    if let Some(path) = find_database_path("Custom\\Claude.ini") {
        if let Ok(entries) = load_database_file(&path) {
            loaded_sources.push(format!("Custom\\Claude.ini ({} rules)", entries.len()));
            rules.extend(entries);
        }
    }

    if let Some(path) = find_database_path("Custom\\Deep Scan.ini") {
        if let Ok(entries) = load_database_file(&path) {
            loaded_sources.push(format!("Custom\\Deep Scan.ini ({} rules)", entries.len()));
            rules.extend(entries);
        }
    }

    (rules, loaded_sources)
}

/// Enumerate browser cookies and detect websites
/// Where a browser keeps its cookie database.
///
/// The old `scan_browser_cookies` never opened a cookie store. It checked whether
/// the file existed and then returned thirteen hardcoded domain names, or five
/// different hardcoded names labelled "System Browser" if no browser was
/// installed. None of it came from the machine.
///
/// Reading domains out of these files means parsing SQLite, which this build has
/// no dependency for. What it can do honestly is say where each store is, how
/// big it is, and how long since it changed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieStore {
    pub browser: String,
    pub path: String,
    pub bytes: u64,
    pub days_since_change: u64,
}

fn store_entry(browser: &str, path: PathBuf) -> Option<CookieStore> {
    let md = fs::metadata(&path).ok()?;
    let days = md
        .modified()
        .ok()
        .and_then(|m| m.elapsed().ok())
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0);
    Some(CookieStore {
        browser: browser.to_string(),
        path: path.display().to_string(),
        bytes: md.len(),
        days_since_change: days,
    })
}

/// Every cookie store that actually exists on this machine.
pub fn list_cookie_stores() -> Vec<CookieStore> {
    let user = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".into());
    let local = format!("{}{}", user, "\\AppData\\Local");
    let roaming = format!("{}{}", user, "\\AppData\\Roaming");

    let mut out = Vec::new();

    // Chromium-family browsers keep a profile directory each, with the store
    // under Network\Cookies.
    let chromium = [
        ("Google Chrome", format!("{}{}", local, "\\Google\\Chrome\\User Data")),
        ("Microsoft Edge", format!("{}{}", local, "\\Microsoft\\Edge\\User Data")),
        ("Brave", format!("{}{}", local, "\\BraveSoftware\\Brave-Browser\\User Data")),
        ("Vivaldi", format!("{}{}", local, "\\Vivaldi\\User Data")),
        ("Opera", format!("{}{}", roaming, "\\Opera Software\\Opera Stable")),
    ];
    for (name, root) in chromium.iter() {
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let candidate = entry.path().join("Network").join("Cookies");
                if candidate.exists() {
                    if let Some(s) = store_entry(name, candidate) {
                        out.push(s);
                    }
                }
            }
        }
    }

    // Firefox keeps one store per profile.
    let ff_root = format!("{}{}", roaming, "\\Mozilla\\Firefox\\Profiles");
    if let Ok(entries) = fs::read_dir(&ff_root) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("cookies.sqlite");
            if candidate.exists() {
                if let Some(s) = store_entry("Mozilla Firefox", candidate) {
                    out.push(s);
                }
            }
        }
    }

    out.sort_by(|a, b| a.browser.cmp(&b.browser));
    out
}

fn get_config_dir() -> PathBuf {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(appdata).join("Vanish");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_cookie_whitelist() -> Vec<String> {
    let path = get_config_dir().join("cookie_whitelist.txt");
    if let Ok(content) = fs::read_to_string(path) {
        return content.lines().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    }
    vec!["google.com".into(), "github.com".into(), "microsoft.com".into()]
}

pub fn save_cookie_whitelist(whitelist: &[String]) -> Result<(), String> {
    let path = get_config_dir().join("cookie_whitelist.txt");
    fs::write(path, whitelist.join("\r\n"))
        .map_err(|e| format!("Failed to save whitelist: {}", e))
}

pub fn load_history() -> Vec<CleanHistoryItem> {
    let path = get_config_dir().join("history.json");
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(items) = serde_json::from_str(&content) {
            return items;
        }
    }
    Vec::new()
}

pub fn record_history(item: &CleanHistoryItem) {
    let mut history = load_history();
    history.insert(0, item.clone());
    if history.len() > 100 {
        history.truncate(100);
    }
    let path = get_config_dir().join("history.json");
    if let Ok(json) = serde_json::to_string_pretty(&history) {
        let _ = fs::write(path, json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "; a comment
# another comment

[Some App*]
Section=Applications
Warning=This removes the application cache
Default=False
DetectFile=%LOCALAPPDATA%\\SomeApp
Detect=HKCU\\Software\\SomeApp
FileKey1=%LOCALAPPDATA%\\SomeApp\\Cache|*.*|RECURSE

[Second Entry]
LangSecRef=3029
DetectFile=%APPDATA%\\Second
";

    #[test]
    fn parses_one_entry_per_section() {
        let entries = parse_ini_content(SAMPLE, false);
        assert_eq!(entries.len(), 2, "expected two entries, got {}", entries.len());
    }

    #[test]
    fn strips_the_trailing_star_from_the_display_name_but_keeps_it_in_the_id() {
        let entries = parse_ini_content(SAMPLE, false);
        assert_eq!(entries[0].name, "Some App");
        assert_eq!(entries[0].id, "Some App*");
    }

    #[test]
    fn reads_warning_and_default_flag() {
        let entries = parse_ini_content(SAMPLE, false);
        assert_eq!(entries[0].warning.as_deref(), Some("This removes the application cache"));
        assert!(!entries[0].default_enabled, "Default=False must disable the entry");
        assert!(entries[1].default_enabled, "an entry with no Default key is enabled");
    }

    #[test]
    fn collects_detect_files_keys_and_file_keys() {
        let entries = parse_ini_content(SAMPLE, false);
        assert_eq!(entries[0].detect_files.len(), 1);
        assert_eq!(entries[0].detect_keys.len(), 1);
        assert_eq!(entries[0].file_keys.len(), 1);
        assert!(matches!(entries[0].file_keys[0].flag, FileKeyFlag::Recurse));
    }

    #[test]
    fn maps_langsecref_to_a_section_name() {
        let entries = parse_ini_content(SAMPLE, false);
        assert_eq!(entries[1].section, "Google Chrome", "3029 is Google Chrome");
    }

    #[test]
    fn records_the_custom_flag() {
        let entries = parse_ini_content(SAMPLE, true);
        assert!(entries.iter().all(|e| e.is_custom));
    }

    #[test]
    fn empty_input_yields_no_entries() {
        assert!(parse_ini_content("", false).is_empty());
        assert!(parse_ini_content("; only comments\n", false).is_empty());
    }
}
