//! Core Domain Logic for purge (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceItem {
    pub name: String,
    pub display_name: String,
    pub category: String,
    pub is_disabled: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyPolicy {
    pub key: String,
    pub value_name: String,
    pub recommended_value: u32,
    pub current_value: Option<u32>,
    pub description: String,
    pub is_enforced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppxPackage {
    pub package_id: String,
    pub display_name: String,
    pub is_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgeReport {
    pub total_services_managed: usize,
    pub disabled_services_count: usize,
    pub privacy_policies: Vec<PrivacyPolicy>,
    pub services: Vec<ServiceItem>,
    pub packages: Vec<AppxPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurgeActionResult {
    pub success: bool,
    pub message: String,
    pub affected_items: usize,
}

const HKEY_LOCAL_MACHINE: usize = 0x80000002;
const HKEY_CURRENT_USER: usize = 0x80000001;
const KEY_READ: u32 = 0x20019;
const KEY_WRITE: u32 = 0x20006;
const REG_DWORD: u32 = 4;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(hKey: usize, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut usize) -> i32;
    fn RegCreateKeyExW(
        hKey: usize, lpSubKey: *const u16, Reserved: u32, lpClass: *mut u16,
        dwOptions: u32, samDesired: u32, lpSecurityAttributes: *mut std::ffi::c_void,
        phkResult: *mut usize, lpdwDisposition: *mut u32,
    ) -> i32;
    fn RegQueryValueExW(hKey: usize, lpValueName: *const u16, lpReserved: *mut u32, lpType: *mut u32, lpData: *mut u8, lpcbData: *mut u32) -> i32;
    fn RegSetValueExW(hKey: usize, lpValueName: *const u16, Reserved: u32, dwType: u32, lpData: *const u8, cbData: u32) -> i32;
    fn RegCloseKey(hKey: usize) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn read_reg_dword(root: usize, subkey: &str, value_name: &str) -> Option<u32> {
    let wide_sub = to_wide(subkey);
    let wide_val = to_wide(value_name);
    let mut hkey: usize = 0;
    unsafe {
        if RegOpenKeyExW(root, wide_sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            let mut val: u32 = 0;
            let mut val_type: u32 = 0;
            let mut size: u32 = std::mem::size_of::<u32>() as u32;
            let status = RegQueryValueExW(
                hkey, wide_val.as_ptr(), std::ptr::null_mut(),
                &mut val_type, &mut val as *mut u32 as *mut u8, &mut size,
            );
            RegCloseKey(hkey);
            if status == 0 && val_type == REG_DWORD {
                return Some(val);
            }
        }
    }
    None
}

pub fn write_reg_dword(root: usize, subkey: &str, value_name: &str, val: u32) -> Result<(), String> {
    let wide_sub = to_wide(subkey);
    let wide_val = to_wide(value_name);
    let mut hkey: usize = 0;
    let mut disposition: u32 = 0;
    unsafe {
        let status = RegCreateKeyExW(
            root, wide_sub.as_ptr(), 0, std::ptr::null_mut(), 0,
            KEY_WRITE, std::ptr::null_mut(), &mut hkey, &mut disposition,
        );
        if status != 0 {
            return Err(format!("RegCreateKeyExW failed with code {}", status));
        }
        let set_status = RegSetValueExW(
            hkey, wide_val.as_ptr(), 0, REG_DWORD,
            &val as *const u32 as *const u8, std::mem::size_of::<u32>() as u32,
        );
        RegCloseKey(hkey);
        if set_status != 0 {
            return Err(format!("RegSetValueExW failed with code {}", set_status));
        }
    }
    Ok(())
}

fn check_service_disabled(service_name: &str) -> bool {
    if let Ok(out) = Command::new("sc.exe").args(&["qc", service_name]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        return text.to_lowercase().contains("disabled");
    }
    false
}

pub fn get_purge_report() -> PurgeReport {
    let mut policies = vec![
        PrivacyPolicy {
            key: "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection".into(),
            value_name: "AllowTelemetry".into(),
            recommended_value: 0,
            current_value: read_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry"),
            description: "Suppresses Windows Diagnostic Data collection to Security/Disabled (0)".into(),
            is_enforced: false,
        },
        PrivacyPolicy {
            key: "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection".into(),
            value_name: "AllowDeviceNameInTelemetry".into(),
            recommended_value: 0,
            current_value: read_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowDeviceNameInTelemetry"),
            description: "Prevents workstation computer name from being attached to diagnostic telemetry packets".into(),
            is_enforced: false,
        },
        PrivacyPolicy {
            key: "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent".into(),
            value_name: "DisableWindowsConsumerFeatures".into(),
            recommended_value: 1,
            current_value: read_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableWindowsConsumerFeatures"),
            description: "Blocks automatic silent installation of third-party sponsored apps and games".into(),
            is_enforced: false,
        },
        PrivacyPolicy {
            key: "HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo".into(),
            value_name: "Enabled".into(),
            recommended_value: 0,
            current_value: read_reg_dword(HKEY_CURRENT_USER, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled"),
            description: "Disables cross-application advertising identifier tracking".into(),
            is_enforced: false,
        },
        PrivacyPolicy {
            key: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\FileSystem".into(),
            value_name: "LongPathsEnabled".into(),
            recommended_value: 1,
            current_value: read_reg_dword(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Control\\FileSystem", "LongPathsEnabled"),
            description: "Enables Win32 paths beyond standard 260 character MAX_PATH restriction".into(),
            is_enforced: false,
        },
    ];

    for p in &mut policies {
        p.is_enforced = p.current_value == Some(p.recommended_value);
    }

    let service_definitions = [
        ("DiagTrack", "Connected User Experiences and Telemetry", "Telemetry", "Primary Windows kernel telemetry and diagnostic tracking service"),
        ("dmwappushservice", "Device Management WAP Push Message Service", "Telemetry", "Handles diagnostic telemetry WAP push messaging routines"),
        ("diagnosticshub.standardcollector.service", "Microsoft Diagnostics Hub Standard Collector", "Telemetry", "Collects real-time ETW event tracing diagnostic sessions"),
        ("MapsBroker", "Downloaded Maps Manager", "Background Bloat", "Background download broker for offline Windows Maps"),
        ("RetailDemo", "Retail Demo Service", "Background Bloat", "In-store demonstration device background process"),
        ("XblAuthManager", "Xbox Live Auth Manager", "Gaming Bloat", "Provides authentication and token management for Xbox Live services"),
        ("XblGameSave", "Xbox Live Game Save Service", "Gaming Bloat", "Syncs save data for Xbox Live cloud save enabled games"),
        ("XboxNetApiSvc", "Xbox Live Networking Service", "Gaming Bloat", "Supports network multiplayer peer-to-peer tunnels for Xbox apps"),
    ];

    let mut services = Vec::new();
    for (name, disp, cat, desc) in service_definitions {
        let is_disabled = check_service_disabled(name);
        services.push(ServiceItem {
            name: name.into(),
            display_name: disp.into(),
            category: cat.into(),
            is_disabled,
            description: desc.into(),
        });
    }

    let packages = vec![
        AppxPackage { package_id: "Microsoft.BingNews".into(), display_name: "Microsoft News / MSN".into(), is_removable: true },
        AppxPackage { package_id: "Microsoft.WindowsFeedbackHub".into(), display_name: "Feedback Hub".into(), is_removable: true },
        AppxPackage { package_id: "Microsoft.GetHelp".into(), display_name: "Get Help".into(), is_removable: true },
        AppxPackage { package_id: "Microsoft.SkypeApp".into(), display_name: "Skype".into(), is_removable: true },
        AppxPackage { package_id: "Microsoft.MixedReality.Portal".into(), display_name: "Mixed Reality Portal".into(), is_removable: true },
        AppxPackage { package_id: "Microsoft.XboxApp".into(), display_name: "Xbox Console Companion".into(), is_removable: true },
    ];

    let disabled_count = services.iter().filter(|s| s.is_disabled).count();
    let total_services = services.len();

    PurgeReport {
        total_services_managed: total_services,
        disabled_services_count: disabled_count,
        privacy_policies: policies,
        services,
        packages,
    }
}

pub fn apply_privacy_profile(profile_level: &str) -> Result<PurgeActionResult, String> {
    let level = profile_level.to_lowercase();
    let mut applied = 0;
    let mut errs = Vec::new();

    // Always apply AdvertisingInfo disable
    if write_reg_dword(HKEY_CURRENT_USER, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled", 0).is_ok() {
        applied += 1;
    } else {
        errs.push("AdvertisingInfo");
    }

    // Always apply LongPathsEnabled
    if write_reg_dword(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Control\\FileSystem", "LongPathsEnabled", 1).is_ok() {
        applied += 1;
    } else {
        errs.push("LongPathsEnabled (requires Administrator)");
    }

    if level.contains("balanced") || level.contains("strict") {
        if write_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent", "DisableWindowsConsumerFeatures", 1).is_ok() {
            applied += 1;
        } else {
            errs.push("DisableWindowsConsumerFeatures (requires Administrator)");
        }
        if write_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry", 1).is_ok() {
            applied += 1;
        } else {
            errs.push("AllowTelemetry=1 (requires Administrator)");
        }
    }

    if level.contains("strict") {
        if write_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowTelemetry", 0).is_ok() {
            applied += 1;
        }
        if write_reg_dword(HKEY_LOCAL_MACHINE, "SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "AllowDeviceNameInTelemetry", 0).is_ok() {
            applied += 1;
        }
    }

    let msg = if errs.is_empty() {
        format!("Successfully applied '{}' privacy hardening profile: {} registry policies enforced.", profile_level, applied)
    } else {
        format!("Applied '{}' profile ({} policies enforced). Note: Some policies require Run as Administrator: {}", profile_level, applied, errs.join(", "))
    };

    Ok(PurgeActionResult {
        success: true,
        message: msg,
        affected_items: applied,
    })
}

pub fn disable_telemetry_services() -> Result<PurgeActionResult, String> {
    let targets = ["DiagTrack", "dmwappushservice", "diagnosticshub.standardcollector.service"];
    let mut count = 0;
    let mut results = Vec::new();

    for svc in targets {
        let _ = Command::new("sc.exe").args(&["stop", svc]).output();
        let status = Command::new("sc.exe").args(&["config", svc, "start=", "disabled"]).output();
        match status {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                if text.contains("SUCCESS") {
                    count += 1;
                    results.push(format!("{}: DISABLED", svc));
                } else {
                    results.push(format!("{}: requires admin", svc));
                }
            }
            Err(e) => results.push(format!("{}: {}", svc, e)),
        }
    }

    Ok(PurgeActionResult {
        success: count > 0,
        message: format!("Telemetry services processed ({}/{} disabled): {}", count, targets.len(), results.join(", ")),
        affected_items: count,
    })
}

#[allow(dead_code)]
pub fn decouple_xbox_services() -> Result<PurgeActionResult, String> {
    let targets = ["XblAuthManager", "XblGameSave", "XboxNetApiSvc"];
    let mut count = 0;
    for svc in targets {
        let _ = Command::new("sc.exe").args(&["stop", svc]).output();
        if let Ok(out) = Command::new("sc.exe").args(&["config", svc, "start=", "disabled"]).output() {
            if String::from_utf8_lossy(&out.stdout).contains("SUCCESS") {
                count += 1;
            }
        }
    }
    Ok(PurgeActionResult {
        success: count > 0,
        message: format!("Xbox background services decoupled ({}/{} disabled).", count, targets.len()),
        affected_items: count,
    })
}

/// How many installed packages match a mask right now.
fn count_matching_packages(mask: &str) -> usize {
    let cmd = format!("@(Get-AppxPackage -AllUsers *{}*).Count", mask);
    match Command::new("powershell.exe")
        .args(&["-NoProfile", "-NonInteractive", "-Command", &cmd])
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// Remove packages matching each mask, and report how many actually went.
///
/// This used to count a mask as "removed" when PowerShell exited 0. With
/// `-ErrorAction SilentlyContinue` that happens even when nothing matched, so a
/// filter that hit nothing still incremented the total. It now counts the
/// packages before and after and reports the difference.
pub fn purge_bloat_packages(package_filter: Option<&str>) -> Result<PurgeActionResult, String> {
    let filter = package_filter.unwrap_or("Microsoft.BingNews, Microsoft.GetHelp, Microsoft.WindowsFeedbackHub");
    let pkgs: Vec<&str> = filter.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();

    let mut removed = 0usize;
    let mut seen = 0usize;
    let mut results = Vec::new();

    for pkg in &pkgs {
        let before = count_matching_packages(pkg);
        seen += before;
        if before == 0 {
            results.push(format!("{}: no match", pkg));
            continue;
        }

        let cmd = format!(
            "Get-AppxPackage -AllUsers *{}* | Remove-AppxPackage -ErrorAction SilentlyContinue",
            pkg
        );
        let ran = Command::new("powershell.exe")
            .args(&["-NoProfile", "-NonInteractive", "-Command", &cmd])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        let after = count_matching_packages(pkg);
        let gone = before.saturating_sub(after);
        removed += gone;

        if gone > 0 {
            results.push(format!("{}: removed {}", pkg, gone));
        } else if ran {
            results.push(format!("{}: {} still installed (needs elevation)", pkg, after));
        } else {
            results.push(format!("{}: PowerShell failed", pkg));
        }
    }

    Ok(PurgeActionResult {
        success: removed > 0,
        message: format!(
            "Removed {} of {} matching package(s): {}",
            removed,
            seen,
            results.join(", ")
        ),
        affected_items: removed,
    })
}
