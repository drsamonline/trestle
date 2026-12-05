//! Pure CLI Binary for titan (Clean-room implementation)
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "titan", version = "1.0.0", about = "Modern System Customizer, Kernel Tuning & Precision Gaming Optimizer")]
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
    #[command(about = "Inspect current customization report, timer resolution, and tweak status")]
    Status,
    #[command(about = "Generate GodMode master control panel folder")]
    Godmode {
        #[arg(short, long)]
        path: Option<String>,
    },
    #[command(about = "Apply or revert a specific system tweak")]
    Tweak {
        #[arg(short, long)]
        id: String,
        #[arg(short, long)]
        enable: bool,
    },
    #[command(about = "Set active power plan (balanced, high-performance, ultimate)")]
    Power {
        #[arg(short, long)]
        plan: String,
    },
    #[command(about = "Set kernel multimedia timer resolution (0.5ms high-precision vs 15.6ms default)")]
    Timer {
        #[arg(short, long, help = "Enable 0.500 ms high-precision multimedia timer")]
        high_precision: bool,
    },
    #[command(about = "Purge inactive process working sets and optimize file cache")]
    TrimRam,
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Status);

    match cmd {
        Commands::Status => {
            let rep = get_system_report();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("=== Titan System Customizer & Kernel Optimizer ===");
                println!("Active Power Scheme: {}", rep.active_power_plan);
                println!("Multimedia Timer:    {:.3} ms (Min: {:.3} ms, Max: {:.3} ms, High-Precision: {})",
                    rep.timer_status.current_resolution_ms,
                    rep.timer_status.min_resolution_ms,
                    rep.timer_status.max_resolution_ms,
                    rep.timer_status.is_high_precision_active);
                println!("Master GodMode GUID: {}", rep.godmode_guid);
                println!("\nKernel & System Tweaks:");
                for t in &rep.tweaks {
                    println!("  - [{:20}] {:<42} : {}", t.category, t.name, if t.enabled { "ACTIVE (Optimized)" } else { "INACTIVE" });
                }
                println!("\nAvailable Power Plans:");
                for p in &rep.power_plans {
                    println!("  - {} (GUID: {}) {}", p.name, p.guid, if p.is_active { "[ACTIVE]" } else { "" });
                }
            }
        }
        Commands::Godmode { path } => {
            match create_godmode_shortcut(path.as_deref()) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Tweak { id, enable } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("reg.exe / compact.exe system tweak") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match apply_tweak(&id, enable) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Power { plan } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("powercfg /setactive") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match set_power_plan(&plan) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Timer { high_precision } => {
            match set_timer_resolution(high_precision) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::TrimRam => {
            match trim_working_set_cache() {
                Ok(rep) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    } else {
                        println!("[✓] RAM Working Set Cleared: {:.1} MB across {} processes. File cache optimized.",
                            rep.working_set_cleared_mb, rep.processes_scanned);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
