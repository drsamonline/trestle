//! Pure CLI Interface for Vanish (Zero Console Flashing on GUI)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license
#![allow(non_snake_case)]

mod core;

use clap::{Parser, Subcommand};
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "vanish",
    about = "Modern Deep Storage Cleaner & Winapp2 Privacy Optimizer",
    version = "1.0.0"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Output telemetry in structured JSON
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect system hardware specs, loaded databases, and detected entries
    Status,

    /// Non-destructive analysis of reclaimable junk files and registry items
    Analyze {
        /// Filter by category/section (e.g. "Google Chrome", "Windows System", "Claude Code")
        #[arg(short, long)]
        category: Option<String>,

        /// Path to custom external Winapp2 INI database
        #[arg(short, long)]
        db: Option<String>,
    },

    /// Purge and reclaim disk space from detected junk files
    Clean {
        /// Filter by category/section
        #[arg(short, long)]
        category: Option<String>,

        /// Automatically shut down the PC after cleaning pass completes
        #[arg(long)]
        shutdown: bool,

        /// Path to custom external Winapp2 INI database
        #[arg(short, long)]
        db: Option<String>,
    },

    /// Show where each browser keeps its cookie store, and the preserve whitelist
    Cookies {
        /// Domain to add to the preserve whitelist
        #[arg(long)]
        keep: Option<String>,

        /// Purge non-whitelisted tracking cookies
        #[arg(long)]
        purge: bool,
    },

    /// List custom INI rules and Claude Code configurations
    Custom,

    /// Display cleaning history and total storage reclaimed
    History,

    /// Download the newest Winapp2.ini from the project that maintains it
    Update {
        /// Also fetch Winapp3.ini, whose own header calls its entries dangerous
        #[arg(long)]
        aggressive: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Status) {
        Commands::Status => {
            let hw = core::get_hardware_specs();
            let (rules, sources) = core::load_all_standard_rules();
            let detected_count = rules.iter().filter(|r| core::is_entry_detected(r)).count();

            if cli.json {
                let payload = serde_json::json!({
                    "hardware": hw,
                    "total_rules_loaded": rules.len(),
                    "detected_rules_active": detected_count,
                    "sources": sources,
                });
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
            } else {
                println!("============================================================");
                println!(" Vanish - Modern Storage Cleaner & Winapp2 Privacy Optimizer");
                println!("============================================================");
                println!(" OS Version:     {}", hw.os_version);
                println!(" Processor:      {}", hw.cpu_brand);
                println!(" Physical RAM:   {} MB total ({} MB available)", hw.total_ram_mb, hw.free_ram_mb);
                println!(" Graphics:       {}", hw.gpu_name);
                println!("------------------------------------------------------------");
                println!(" Loaded Cleaning Rules:    {}", rules.len());
                println!(" Active Detected Rules:    {}", detected_count);
                println!(" Rule Sources:             {}", sources.join(", "));
                println!(" Run 'vanish analyze' to scan for reclaimable storage.");
                println!("============================================================");
            }
        }

        Commands::Analyze { category, db } => {
            let mut rules = if let Some(custom_db) = db {
                let p = Path::new(&custom_db);
                if p.exists() {
                    core::load_database_file(p).unwrap_or_else(|_| core::load_builtin_rules())
                } else {
                    core::load_builtin_rules()
                }
            } else {
                core::load_all_standard_rules().0
            };

            if let Some(cat) = &category {
                let cat_lower = cat.to_lowercase();
                rules.retain(|r| r.section.to_lowercase().contains(&cat_lower));
            }

            let report = core::analyze_all(&rules, &[]);

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                println!("=== VANISH STORAGE ANALYSIS (DRY RUN) ===");
                println!("Scanned {} rules in {} ms. Found {} active entries.\n", report.total_entries_scanned, report.scan_duration_ms, report.active_entries_count);

                for item in &report.items {
                    let mb = (item.total_bytes as f64) / (1024.0 * 1024.0);
                    println!("[+] {:<35} | {:>4} files | {:>8.2} MB | [{}]", item.entry_name, item.file_count, mb, item.section);
                    if let Some(warn) = &item.warning {
                        println!("    ⚠ Note: {}", warn);
                    }
                }

                println!("------------------------------------------------------------");
                let total_mb = (report.total_bytes_found as f64) / (1024.0 * 1024.0);
                println!("Total Candidate Files:   {}", report.total_files_found);
                println!("Total Reclaimable Space: {:.2} MB ({:.2} GB)", total_mb, total_mb / 1024.0);
                println!("Run 'vanish clean' to purge these items.");
            }
        }

        Commands::Clean { category, shutdown, db } => {
            // Machine-wide paths in the rule set need an administrator token.
            // See docs/AUDIT.md O1.
            if let Err(e) = common_ui::require_elevation("vanish clean") {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            let mut rules = if let Some(custom_db) = db {
                let p = Path::new(&custom_db);
                if p.exists() {
                    core::load_database_file(p).unwrap_or_else(|_| core::load_builtin_rules())
                } else {
                    core::load_builtin_rules()
                }
            } else {
                core::load_all_standard_rules().0
            };

            if let Some(cat) = &category {
                let cat_lower = cat.to_lowercase();
                rules.retain(|r| r.section.to_lowercase().contains(&cat_lower));
            }

            println!("[*] Scanning system for safe junk removal...");
            let scan_report = core::analyze_all(&rules, &[]);

            println!("[*] Executing CleanGuard safe deletion across {} entries...", scan_report.active_entries_count);
            let clean_report = core::clean_scan_result(&scan_report, &[]);

            // Record in history
            let hist_item = core::CleanHistoryItem {
                timestamp: chrono_now_string(),
                files_deleted: clean_report.total_files_deleted,
                bytes_reclaimed: clean_report.total_bytes_reclaimed,
                entries_cleaned: scan_report.active_entries_count,
            };
            core::record_history(&hist_item);

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&clean_report).unwrap());
            } else {
                let mb = (clean_report.total_bytes_reclaimed as f64) / (1024.0 * 1024.0);
                println!("\n=== VANISH CLEANING SUMMARY ===");
                println!("Files Deleted:          {}", clean_report.total_files_deleted);
                println!("Registry Items Purged:  {}", clean_report.total_registry_deleted);
                println!("Disk Space Reclaimed:   {:.2} MB ({:.2} GB)", mb, mb / 1024.0);
                println!("Locked / Skipped:       {}", clean_report.skipped_locked_count);
                println!("Duration:               {} ms", clean_report.duration_ms);

                if !clean_report.deleted_files_sample.is_empty() {
                    println!("\nSample of Cleaned Items:");
                    for s in &clean_report.deleted_files_sample {
                        println!(" - {}", s);
                    }
                }
            }

            if shutdown {
                println!("[*] Initiating system shutdown as requested...");
                let _ = std::process::Command::new("shutdown.exe").args(&["/s", "/t", "30"]).spawn();
            }
        }

        Commands::Cookies { keep, purge } => {
            if let Some(domain) = keep {
                let mut list = core::load_cookie_whitelist();
                if !list.contains(&domain) {
                    list.push(domain.clone());
                    let _ = core::save_cookie_whitelist(&list);
                    println!("[✓] Domain '{}' added to cookie whitelist.", domain);
                } else {
                    println!("[*] Domain '{}' is already in cookie whitelist.", domain);
                }
            }

            let stores = core::list_cookie_stores();
            let whitelist = core::load_cookie_whitelist();

            if purge {
                eprintln!("Error: deleting cookies is not implemented. This build can read the");
                eprintln!("       SQLite stores but has no SQLite library, so it cannot remove");
                eprintln!("       rows from them. Clear cookies in the browser instead.");
                std::process::exit(1);
            } else if cli.json {
                println!("{}", serde_json::to_string_pretty(&stores).unwrap());
            } else {
                println!("=== BROWSER COOKIE STORES ON THIS MACHINE ===");
                if stores.is_empty() {
                    println!(" No cookie store found for Chrome, Edge, Brave, Vivaldi, Opera or Firefox.");
                }
                for s in &stores {
                    println!(
                        " {:<18} {:>7.1} MB  changed {} days ago  {}",
                        s.browser,
                        s.bytes as f64 / (1024.0 * 1024.0),
                        s.days_since_change,
                        s.path
                    );
                }
                println!();
                println!(" Preserve whitelist: {} domain(s){}", whitelist.len(),
                         if whitelist.is_empty() { " — empty" } else { "" });
                for d in whitelist.iter().take(20) {
                    println!("   keep {}", d);
                }
                println!();
                println!(" Reading the domains inside a store needs SQLite, which this build");
                println!(" does not link. Deleting them is not implemented.");
            }
        }
        Commands::Custom => {
            let custom_dir = Path::new("Custom");
            println!("=== CUSTOM CLEANING RULES INVENTORY ===");
            if custom_dir.exists() {
                if let Ok(entries) = std::fs::read_dir(custom_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().and_then(|s| s.to_str()) == Some("ini") {
                            println!("[+] Rule File: {}", path.display());
                            if let Ok(rules) = core::load_database_file(&path) {
                                for r in rules {
                                    println!("    - {} [{}] (FileKeys: {}, RegKeys: {})", r.name, r.section, r.file_keys.len(), r.reg_keys.len());
                                }
                            }
                        }
                    }
                }
            } else {
                println!("No 'Custom/' folder found in current directory.");
            }
        }

        Commands::History => {
            let history = core::load_history();
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&history).unwrap());
            } else {
                println!("=== VANISH CLEANING HISTORY ===");
                if history.is_empty() {
                    println!("No recorded cleanings yet. Run 'vanish clean' to begin.");
                } else {
                    for h in &history {
                        let mb = (h.bytes_reclaimed as f64) / (1024.0 * 1024.0);
                        println!(" [{}] Reclaimed: {:>8.2} MB | Files: {:>5} | Entries: {:>3}", h.timestamp, mb, h.files_deleted, h.entries_cleaned);
                    }
                }
            }
        }
        Commands::Update { aggressive } => {
            match core::update_databases(aggressive) {
                Ok(list) => {
                    if cli.json {
                        println!("{}", serde_json::to_string_pretty(&list).unwrap());
                    } else {
                        println!("=== Cleaner rule set updated ===");
                        for u in &list {
                            println!(
                                "[+] {:<14} {:>6} entries  {:>7.1} KB  {}",
                                u.name, u.entries, u.bytes as f64 / 1024.0, u.path
                            );
                        }
                        println!();
                        println!("Source: {} (CC-BY-SA-4.0)", list.first().map(|u| u.source.as_str()).unwrap_or("github.com/MoscaDotTo/Winapp2"));
                        println!("Winapp3.ini contains entries its own maintainers call dangerous. Preview with 'vanish analyze' before cleaning.");
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}

fn chrono_now_string() -> String {
    let now = std::time::SystemTime::now();
    let since = now.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    format!("Unix Epoch: {}", since)
}
