//! Pure CLI Binary for servant
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "servant", version = "1.0.0", about = "Modern Windows Image Servicing & Component Repair CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    // global so `tool <command> --json` works as well as `tool --json <command>`.
    // It was not, and the README example `purge status --json` failed with
    // "unexpected argument" — caught by the CI smoke run. See docs/AUDIT.md O12.
    #[arg(long, global = true, help = "Output telemetry in structured JSON")]
    json: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[command(about = "Check component store health and pending operations")]
    Status,
    #[command(about = "Execute System File Checker (SFC) verification scan")]
    Sfc,
    #[command(about = "Execute DISM RestoreHealth against Windows component store")]
    Restore,
    #[command(about = "Sideload / provision an AppX or MSIX package")]
    Appx {
        #[arg(short, long)]
        package: String,
    },
    #[command(about = "Export all installed third-party drivers to directory")]
    Drivers {
        #[arg(short, long)]
        out: String,
    },
    #[command(about = "Clean up WinSxS supersedence and reset base")]
    Cleanup,
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Status);

    match cmd {
        Commands::Status => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("dism /Online /Cleanup-Image /CheckHealth") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            let st = check_health();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&st).unwrap());
            } else {
                println!("=== Windows Servicing Health Status ===");
                println!("Component Store State: {}", if st.component_store_healthy { "HEALTHY" } else { "DEGRADED" });
                println!("Corruption Detected: {}", st.corruption_detected);
                println!("Pending Reboot Required: {}", st.pending_reboot);
                println!("WinSxS Footprint: {} MB", st.winsxs_size_mb);
            }
        }
        Commands::Sfc => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("sfc /scannow") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match run_sfc_scan() {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Restore => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("dism /Online /Cleanup-Image /RestoreHealth") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match dism_restore_health() {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Appx { package } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("Add-AppxPackage") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match sideload_appx(&package) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Drivers { out } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("pnputil /export-driver") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match export_drivers(&out) {
                Ok(count) => println!("[✓] Successfully exported {} driver packages to '{}'.", count, out),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Cleanup => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("dism /Online /Cleanup-Image /StartComponentCleanup") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match cleanup_winsxs() {
                Ok(reclaimed) => println!("[✓] Component cleanup completed. {} MB space reclaimed.", reclaimed),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
