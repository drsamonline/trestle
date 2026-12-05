//! Pure CLI Binary for frame
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "frame", version = "1.0.0", about = "Modern Borderless Window Manager & Gaming Display Frame CLI")]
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
    #[command(about = "List running application windows")]
    List,
    #[command(about = "Make target window borderless fullscreen")]
    Borderless {
        #[arg(short, long)]
        hwnd: usize,
    },
    #[command(about = "Toggle always-on-top topmost state of window")]
    Topmost {
        #[arg(short, long)]
        hwnd: usize,
        #[arg(short, long)]
        enable: bool,
    },
    #[command(about = "Restore original window caption and borders")]
    Restore {
        #[arg(short, long)]
        hwnd: usize,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::List);

    match cmd {
        Commands::List => {
            let wins = enumerate_windows();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&wins).unwrap());
            } else {
                println!("=== Running Desktop Windows ===");
                for w in wins {
                    println!("- [0x{:X}] {} ({}) - {}x{} {}", w.hwnd, w.title, w.process, w.width, w.height, if w.is_topmost { "[TOPMOST]" } else { "" });
                }
            }
        }
        Commands::Borderless { hwnd } => {
            match make_borderless(hwnd) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Topmost { hwnd, enable } => {
            match toggle_topmost(hwnd, enable) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Restore { hwnd } => {
            match restore_window(hwnd) {
                Ok(msg) => println!("[✓] {}", msg),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
