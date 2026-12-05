//! Pure CLI Binary for sonar
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "sonar", version = "1.0.0", about = "Modern Network IP Subnet Scanner & Port Prober CLI")]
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
    #[command(about = "Scan IPv4 subnet range for active online hosts")]
    Scan {
        #[arg(short, long, default_value = "192.168.1.0/24")]
        subnet: String,
    },
    #[command(about = "Probe specific host for open TCP listening ports")]
    Probe {
        #[arg(short, long)]
        host: String,
        #[arg(short, long, value_delimiter = ',', default_values_t = vec![21, 22, 80, 443, 445, 3389, 8080])]
        ports: Vec<u16>,
    },
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Scan { subnet: "192.168.1.0/24".into() });

    match cmd {
        Commands::Scan { subnet } => {
            match scan_subnet(&subnet) {
                Ok(rep) => {
                    if args.json {
                        println!("{}", serde_json::to_string_pretty(&rep).unwrap());
                    } else {
                        println!("=== Sonar Subnet Scan: {} ===", rep.subnet);
                        println!("Total Addresses Scanned: {}", rep.total_hosts_scanned);
                        println!("Active Hosts Responding:");
                        for h in &rep.active_hosts {
                            println!("  - {:<15} | {:<20} | {:>2}ms | Ports: {:?}", h.ip, h.hostname, h.ping_ms, h.open_ports);
                        }
                    }
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
        Commands::Probe { host, ports } => {
            match probe_ports(&host, &ports) {
                Ok(open) => {
                    println!("=== Port Probe: {} ===", host);
                    println!("Open Listening Ports: {:?}", open);
                }
                Err(e) => { eprintln!("Error: {}", e); std::process::exit(1); }
            }
        }
    }
}
