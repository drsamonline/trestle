//! Pure CLI Binary for unveil
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "unveil", version = "1.0.0", about = "Modern Universal Archive & Installer Extractor CLI")]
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
    #[command(about = "Inspect and identify archive or installer format")]
    Detect {
        #[arg(short, long)]
        path: String,
    },
    #[command(about = "List contents of archive without extracting")]
    List {
        #[arg(short, long)]
        path: String,
    },
    #[command(about = "Extract archive or installer with Zip-Slip path sanitization")]
    Extract {
        #[arg(short, long)]
        path: String,
        #[arg(short, long)]
        out: String,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Detect { path: "package.zip".into() });

    match cmd {
        Commands::Detect { path } => {
            match detect_format(&path) {
                Ok(det) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&det).unwrap());
                    } else {
                        println!("=== Unveil Format Detection ===");
                        println!("Target: {}", path);
                        println!("Format: {}", det.format);
                        println!("Magic Header: {}", det.magic_header);
                        println!("Compression: {}", det.compression_type);
                        println!("Is Executable Installer: {}", det.is_installer);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::List { path } => {
            match list_archive(&path) {
                Ok(entries) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&entries).unwrap());
                    } else {
                        println!("=== Archive Contents: {} ===", path);
                        for e in entries {
                            println!("  {} ({} bytes -> {} bytes)", e.path, e.compressed_size, e.uncompressed_size);
                        }
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Extract { path, out } => {
            match extract_archive(&path, &out) {
                Ok(count) => println!("[✓] Extracted {} payload files safely to '{}'.", count, out),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
