//! Pure CLI Binary for ignite
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "ignite", version = "1.0.0", about = "Modern Bootloader BCD Editor & Bootable Drive Creator CLI")]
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
    #[command(about = "Display BCD boot menu entries and removable USB drives")]
    Status,
    #[command(about = "Set bootloader selection timeout in seconds")]
    Timeout {
        #[arg(short, long)]
        seconds: u32,
    },
    #[command(about = "Author bootable USB drive from ISO disc image")]
    Burn {
        #[arg(short, long)]
        iso: String,
        #[arg(short, long)]
        drive: String,
        #[arg(short, long, default_value = "FAT32")]
        fs: String,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Status);

    match cmd {
        Commands::Status => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("bcdedit /enum") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            let rep = get_boot_report();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("=== BCD Boot Configuration & Drives ===");
                println!("Timeout: {}s | Default: {}", rep.timeout_seconds, rep.default_entry);
                println!("\nBoot Entries:");
                for e in &rep.entries {
                    println!("  - [{}] {} (Path: {}) {}", e.guid, e.description, e.path, if e.is_default { "[DEFAULT]" } else { "" });
                }
                println!("\nDetected Removable USB Media:");
                for d in &rep.available_usb_disks {
                    println!("  - {} [{}] ({:.1} GB, {})", d.drive_letter, d.label, d.size_gb, d.file_system);
                }
            }
        }
        Commands::Timeout { seconds } => {
            // Needs an administrator token — say so, instead of surfacing a raw
            // exit code from the Windows tool. See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("bcdedit /timeout") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match set_timeout(seconds) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Burn { iso, drive, fs } => {
            match create_bootable_usb(&iso, &drive, &fs) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
