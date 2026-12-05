//! Pure CLI Binary for purge (Clean-room implementation)
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "purge", version = "1.0.0", about = "Modern OS Debloater, Privacy Purifier & Service Decoupler")]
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
    #[command(about = "Inspect debloater status, managed services, and privacy policies")]
    Status,
    #[command(about = "Apply privacy hardening profile (basic, balanced, strict)")]
    Profile {
        #[arg(short, long, default_value = "balanced")]
        level: String,
    },
    #[command(about = "Disable all background telemetry and diagnostic tracking services")]
    Services,
    #[command(about = "Remove sponsored consumer AppX packages and bloatware")]
    Packages {
        #[arg(short, long)]
        filter: Option<String>,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Status);

    match cmd {
        Commands::Status => {
            let rep = get_purge_report();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("=== Purge OS Debloater & Privacy Purifier ===");
                println!("Services Managed: {} (Disabled: {})", rep.total_services_managed, rep.disabled_services_count);
                println!("\nActive Privacy Policies:");
                for p in &rep.privacy_policies {
                    println!("  - {:<32} : {} (Recommended: {})", p.value_name, if p.is_enforced { "ENFORCED" } else { "NOT ENFORCED" }, p.recommended_value);
                }
                println!("\nDecoupled Services:");
                for s in &rep.services {
                    println!("  - [{:15}] {:<38} : {}", s.category, s.name, if s.is_disabled { "DISABLED (Safe)" } else { "RUNNING" });
                }
                println!("\nRemovable Consumer Packages:");
                for pkg in &rep.packages {
                    println!("  - {:<32} ({})", pkg.display_name, pkg.package_id);
                }
            }
        }
        Commands::Profile { level } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("writing privacy policy values to HKLM") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match apply_privacy_profile(&level) {
                Ok(res) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&res).unwrap());
                    } else {
                        println!("[✓] {}", res.message);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Services => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("sc.exe config") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match disable_telemetry_services() {
                Ok(res) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&res).unwrap());
                    } else {
                        println!("[✓] {}", res.message);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Packages { filter } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("Remove-AppxPackage") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match purge_bloat_packages(filter.as_deref()) {
                Ok(res) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&res).unwrap());
                    } else {
                        println!("[✓] {}", res.message);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
