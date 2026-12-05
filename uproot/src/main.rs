//! Pure CLI Binary for uproot
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "uproot", version = "1.0.0", about = "Modern Deep Application Uninstaller & Residue Cleaner CLI")]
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
    #[command(about = "List installed Win32 software and UWP provisioned applications")]
    List,
    #[command(about = "Scan filesystem and registry for leftover residues")]
    Scan {
        #[arg(short, long)]
        name: String,
    },
    #[command(about = "Purge leftover residue files and registry entries")]
    Purge {
        #[arg(short, long)]
        name: String,

        /// Actually delete. Without this the command reports what it would remove
        #[arg(long)]
        yes: bool,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::List);

    match cmd {
        Commands::List => {
            let apps = list_apps();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&apps).unwrap());
            } else {
                println!("=== Installed Software Catalog ({} items) ===", apps.len());
                for a in apps {
                    println!("- {} [{}] (v{}, {} MB) - {}", a.name, a.publisher, a.version, a.install_size_mb, if a.is_uwp { "UWP" } else { "Win32" });
                }
            }
        }
        Commands::Scan { name } => {
            match scan_residue(&name) {
                Ok(rep) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    } else {
                        println!("=== Residue Analysis: {} ===", rep.app_name);
                        println!("Orphaned Files & Folders:");
                        for f in &rep.file_paths { println!("  - {}", f); }
                        println!("\nOrphaned Registry Keys:");
                        for k in &rep.registry_keys { println!("  - {}", k); }
                        println!("\nTotal Waste: {} bytes", rep.total_residue_bytes);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Purge { name, yes } => {
            let rep = match scan_residue(&name) {
                Ok(r) => r,
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            };
            match purge_residue(&rep, yes) {
                Ok(r) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&r).unwrap());
                    } else if r.dry_run {
                        println!("=== DRY RUN - nothing was deleted ===");
                        println!(" '{}': {} path(s), {:.1} KB would be removed.", name, r.paths_removed.len(), r.bytes_removed as f64 / 1024.0);
                        for p in &r.paths_removed {
                            println!("   would remove  {}", p);
                        }
                        println!();
                        println!(" Re-run with --yes to delete them.");
                    } else {
                        println!("=== PURGED ===");
                        println!(" '{}': {} path(s) removed, {:.1} KB freed.", name, r.paths_removed.len(), r.bytes_removed as f64 / 1024.0);
                        for p in &r.paths_removed {
                            println!("   removed  {}", p);
                        }
                    }
                    for p in &r.refused {
                        println!("   refused  {}", p);
                    }
                    if !r.registry_keys_kept.is_empty() {
                        println!();
                        println!(" Registry keys found but not removed (needs elevation, not implemented):");
                        for k in &r.registry_keys_kept {
                            println!("   {}", k);
                        }
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
