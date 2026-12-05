//! Pure CLI Binary for trim
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "trim", version = "1.0.0", about = "Modern RAM Working Set Optimizer & Cache Purger CLI")]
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
    #[command(about = "RAM, working-set, standby and modified-list telemetry, measured from the kernel")]
    Status,
    #[command(about = "Trim working set across running desktop processes")]
    WorkingSet,
    #[command(about = "Flush Windows standby memory list back to free memory")]
    Standby,
    #[command(about = "Flush the modified page list to disk (dirty pages, not the file-cache working set)")]
    Cache,
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Status);

    match cmd {
        Commands::Status => {
            let m = get_memory_telemetry();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&m).unwrap());
            } else {
                println!("=== RAM & Working Set Telemetry ===");
                println!("Total Physical RAM: {} MB", m.total_ram_mb);
                println!("Used RAM: {} MB ({}%)", m.used_ram_mb, m.memory_load_percent);
                println!("Available RAM: {} MB", m.available_ram_mb);
                println!("Standby Memory List: {} MB", m.standby_list_mb);
                println!("Modified Page List: {} MB", m.modified_list_mb);
            }
        }
        Commands::WorkingSet => {
            match purge_working_set() {
                Ok(freed) => println!("[✓] Working sets trimmed. {} MB returned to available pool.", freed),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Standby => {
            // Both flush calls need SeProfileSingleProcessPrivilege.
            if let Err(e) = common_ui::require_elevation("NtSetSystemInformation(MemoryPurgeStandbyList)") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match purge_standby_list() {
                Ok(freed) => println!("[✓] Standby memory list purged. {} MB converted to free RAM.", freed),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Cache => {
            // Both flush calls need SeProfileSingleProcessPrivilege.
            if let Err(e) = common_ui::require_elevation("NtSetSystemInformation(MemoryFlushModifiedList)") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            match purge_system_file_cache() {
                Ok(freed) => println!("[✓] System file cache purged. {} MB released.", freed),
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
