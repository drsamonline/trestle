//! Pure CLI Binary for swift
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "swift", version = "1.0.0", about = "File and directory copy, comparison and checksum")]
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
    #[command(about = "Copy a file, or a directory tree across parallel workers, with optional verification")]
    Copy {
        #[arg(short, long)]
        src: String,
        #[arg(short, long)]
        dst: String,
        #[arg(short, long)]
        verify: bool,
    },
    #[command(about = "Compare or synchronise two directory trees (modes: diff, update, sync)")]
    Sync {
        #[arg(short, long)]
        src: String,
        #[arg(short, long)]
        dst: String,
        #[arg(short, long, default_value = "diff")]
        mode: String,
    },
    #[command(about = "Compute an FNV-1a (64-bit) checksum — a corruption check, not a cryptographic one")]
    Hash {
        #[arg(short, long)]
        path: String,
        #[arg(short, long, default_value = "sha256")]
        algo: String,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Hash { path: "sample.dat".into(), algo: "sha256".into() });

    match cmd {
        Commands::Copy { src, dst, verify } => {
            match copy_files(&src, &dst, verify) {
                Ok(m) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&m).unwrap());
                    } else {
                        println!("=== Swift File Transfer Completed ===");
                        println!("Files Transferred: {}", m.files_transferred);
                        println!("Bytes Transferred: {} ({:.1} MB)", m.bytes_transferred, m.bytes_transferred as f64 / 1048576.0);
                        println!("Transfer Throughput: {:.1} MB/s", m.speed_mb_s);
                        println!("Duration: {:.2}s", m.duration_seconds);
                        println!("Verified Checksum: {}", m.checksum_verified);
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Sync { src, dst, mode } => {
            match sync_directories(&src, &dst, &mode) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Hash { path, algo } => {
            match calculate_hash(&path, &algo) {
                Ok(h) => println!("{} ({}) = {}", path, algo.to_uppercase(), h),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
