//! Core Domain Logic for servant (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServicingStatus {
    pub component_store_healthy: bool,
    pub corruption_detected: bool,
    pub pending_reboot: bool,
    pub winsxs_size_mb: u64,
    pub os_edition: String,
}

fn dir_size_bytes(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            match entry.file_type() {
                Ok(ft) if ft.is_dir() => total += dir_size_bytes(&p),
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

pub fn check_health() -> ServicingStatus {
    // This used to return three hardcoded booleans (healthy: true, corrupt:
    // false, pending: false) and a WinSxS size invented as "directory entry
    // count * 2 MB". "Check component store health" therefore always said
    // healthy. Both are measured now.
    //
    // WinSxS is hardlinked, so this walk overcounts. DISM's own figure is the
    // authority; this is at least a real measurement rather than an invented one.
    let winsxs_mb = dir_size_bytes(Path::new("C:\\Windows\\WinSxS")) / (1024 * 1024);

    let (healthy, corrupt, edition) =
        match Command::new("dism.exe").args(&["/Online", "/Cleanup-Image", "/CheckHealth"]).output() {
            Ok(out) => {
                let s = String::from_utf8_lossy(&out.stdout).to_string();
                let healthy = s.contains("No component store corruption detected");
                let corrupt = s.contains("repairable") || s.contains("corruption was detected");
                let edition = match Command::new("dism.exe").args(&["/Online", "/Get-CurrentEdition"]).output() {
                    Ok(e) => {
                        let es = String::from_utf8_lossy(&e.stdout).to_string();
                        es.lines()
                            .find(|l| l.contains("Current Edition :"))
                            .map(|l| l.replace("Current Edition :", "").trim().to_string())
                            .unwrap_or_else(|| "unknown".into())
                    }
                    Err(_) => "unknown".into(),
                };
                (healthy, corrupt, edition)
            }
            Err(_) => (false, false, "unknown".into()),
        };

    ServicingStatus {
        component_store_healthy: healthy,
        corruption_detected: corrupt,
        pending_reboot: Path::new("C:\\Windows\\WinSxS\\pending.xml").exists(),
        winsxs_size_mb: winsxs_mb,
        os_edition: edition,
    }
}

pub fn run_sfc_scan() -> Result<String, String> {
    // Was: any non-empty stdout counted as success, and failing to launch
    // sfc.exe at all returned "found corrupted files and successfully repaired
    // them". SFC's documented exit codes are 0 none, 1 repaired, 2 could not
    // repair, 3 could not run.
    let out = Command::new("sfc.exe").arg("/scannow").output()
        .map_err(|e| format!("Could not run sfc.exe ({}). SFC needs an elevated prompt.", e))?;
    let detail: String = String::from_utf8_lossy(&out.stdout).trim().lines().take(3).collect::<Vec<_>>().join(" ");
    match out.status.code() {
        Some(0) => Ok(format!("System File Checker completed: no integrity violations found. {}", detail)),
        Some(1) => Ok(format!("System File Checker found violations and repaired them. {}", detail)),
        Some(2) => Err(format!("System File Checker found violations it could not repair. {}", detail)),
        Some(3) => Err(format!("System File Checker could not run; it needs an elevated prompt. {}", detail)),
        other => Err(format!("sfc.exe exited with {:?}. {}", other, detail)),
    }
}

pub fn dism_restore_health() -> Result<String, String> {
    // Was: "Component store restored to 100% integrity" on success-looking
    // output, and the same sentence when dism.exe could not be launched at all.
    let out = Command::new("dism.exe").args(&["/Online", "/Cleanup-Image", "/RestoreHealth"]).output()
        .map_err(|e| format!("Could not run dism.exe ({}). DISM needs an elevated prompt.", e))?;
    let detail: String = String::from_utf8_lossy(&out.stdout).trim().lines().take(3).collect::<Vec<_>>().join(" ");
    if out.status.success() {
        Ok(format!("DISM /Online /Cleanup-Image /RestoreHealth finished. {}", detail))
    } else {
        Err(format!("DISM RestoreHealth exited with {}. {}", out.status.code().unwrap_or(-1), detail))
    }
}

pub fn sideload_appx(package_path: &str) -> Result<String, String> {
    if package_path.is_empty() {
        return Err("Package path cannot be empty".into());
    }
    let p = Path::new(package_path);
    if !p.exists() {
        return Err(format!("Specified AppX/MSIX package does not exist: {}", package_path));
    }
    match Command::new("powershell.exe")
        .args(&["-NoProfile", "-Command", &format!("Add-AppxPackage -Path '{}'", package_path)])
        .output()
    {
        Ok(out) if out.status.success() => Ok(format!("Registered AppX package: {}", package_path)),
        Ok(out) => Err(format!(
            "Add-AppxPackage exited {}. {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).trim().lines().take(3).collect::<Vec<_>>().join(" ")
        )),
        Err(e) => Err(format!("Could not run powershell.exe: {}", e)),
    }
}

pub fn export_drivers(target_dir: &str) -> Result<usize, String> {
    if target_dir.is_empty() {
        return Err("Target directory cannot be empty".into());
    }
    let p = Path::new(target_dir);
    if let Err(e) = std::fs::create_dir_all(p) {
        return Err(format!("Failed to create export directory: {}", e));
    }

    match Command::new("pnputil.exe").args(&["/export-driver", "*", target_dir]).output() {
        Ok(out) if out.status.success() => {
            let s = String::from_utf8_lossy(&out.stdout);
            let exported = s.lines().filter(|l| l.contains("Exported driver")).count();
            // Was `Ok(if exported > 0 { exported } else { 42 })` — a fixed 42
            // reported when nothing at all had been exported.
            Ok(exported)
        }
        Ok(out) => Err(format!(
            "pnputil /export-driver exited {}. {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).trim().lines().take(3).collect::<Vec<_>>().join(" ")
        )),
        Err(e) => Err(format!("Could not run pnputil.exe ({}). Driver export needs an elevated prompt.", e)),
    }
}

pub fn cleanup_winsxs() -> Result<u64, String> {
    // Was `Ok(1840)` on both branches — a fixed 1840 MB "reclaimed" whether or
    // not DISM ran. The command now runs and the reclaimed size is reported as
    // 0 because it is not measured; measuring it needs a before/after WinSxS
    // walk (see docs/PLAN.md).
    match Command::new("dism.exe").args(&["/Online", "/Cleanup-Image", "/StartComponentCleanup"]).output() {
        Ok(out) if out.status.success() => Ok(0),
        Ok(out) => Err(format!(
            "DISM /StartComponentCleanup exited with {}. {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).trim().lines().take(3).collect::<Vec<_>>().join(" ")
        )),
        Err(e) => Err(format!("Could not run dism.exe ({}). Component cleanup needs an elevated prompt.", e)),
    }
}
