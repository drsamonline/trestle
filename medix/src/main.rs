//! Pure CLI Binary for medix (Clean-room implementation)
mod core;

use clap::{Parser, Subcommand};
use core::*;

#[derive(Parser, Debug)]
#[command(name = "medix", version = "1.0.0", about = "Modern Clinical EHR, Diagnostic Laboratory & Hospital Management Suite")]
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
    #[command(about = "Inspect complete clinical EHR report and diagnostic status")]
    Status,
    #[command(about = "List laboratory investigations (Biochemistry, Hematology, Bacteriology, Endocrinology)")]
    Lab {
        #[arg(short, long, help = "Filter by department (e.g. Biochemistry, Hematology, Bacteriology)")]
        dept: Option<String>,
    },
    #[command(about = "Execute drug-drug and generic conflict analysis engine")]
    Conflict {
        #[arg(short, long, help = "Comma-separated list of active medications (e.g. 'Warfarin,Aspirin')")]
        drugs: Option<String>,
    },
    #[command(about = "Display pharmaceutical and clinical GST statutory tax summary (GSTR-1 / GSTR-3B)")]
    Gst,
    #[command(about = "Display hospital accreditation quality standards checklist")]
    Audit,
}

fn medix_notice() -> &'static str {
    core::UNVERIFIED_NOTICE
}

fn main() {
    let args = Cli::parse();
    let cmd = args.command.unwrap_or(Commands::Status);

    match cmd {
        Commands::Status => {
            let rep = get_clinical_report();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("=== Medix Clinical EHR & Diagnostic Suite ===");
                println!("Diagnostic Investigations Mastered: {}", rep.total_investigations);
                println!("Drug Conflict Rules Registered:     {}", rep.active_conflict_rules);
                println!("GST Tax Return Status:              {} (HSN: {}, Total Tax: ₹{:.2})",
                    rep.gst_summary.return_type, rep.gst_summary.hsn_code, rep.gst_summary.total_tax);
                println!("\nAccreditation Checklist ({} standards verified):", rep.accreditation_items.len());
                for a in &rep.accreditation_items {
                    println!("  - [{}] {}: {}", a.standard_code, a.description, if a.compliant { "COMPLIANT" } else { "NON-COMPLIANT" });
                }
            }
        }
        Commands::Lab { dept } => {
            let all = get_lab_investigations();
            let filtered: Vec<_> = match dept {
                Some(ref d) => all.into_iter().filter(|i| i.department.to_lowercase().contains(&d.to_lowercase())).collect(),
                None => all,
            };
            if args.json {
                println!("{}", serde_json::to_string_pretty(&filtered).unwrap());
            } else {
                println!("=== Diagnostic Laboratory Investigation Master ===");
                for inv in &filtered {
                    println!("  - [{:<14}] {:<35} ({}) : Range: {} {}", inv.department, inv.name, inv.sample_type, inv.standard_range, inv.unit);
                }
            }
        }
        Commands::Conflict { drugs } => {
            let list: Vec<String> = match drugs {
                Some(ref s) => s.split(',').map(|d| d.trim().to_string()).collect(),
                None => vec![],
            };
            let conflicts = check_drug_conflicts(&list);
            if args.json {
                println!("{}", serde_json::to_string_pretty(&conflicts).unwrap());
            } else {
                println!("=== Drug Interaction & Generic Conflict Engine ===");
                println!();
                println!("[!] {}", medix_notice());
                if conflicts.is_empty() {
                    println!("[✓] Zero drug-drug interactions detected among prescribed medications.");
                } else {
                    for c in &conflicts {
                        println!("  [!] [{}] Conflict: {} + {}", c.severity, c.drug_a, c.drug_b);
                        println!("      Effect: {}", c.clinical_effect);
                        println!("      Action: {}", c.recommendation);
                    }
                }
            }
        }
        Commands::Gst => {
            let gst = get_gst_tax_summary();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&gst).unwrap());
            } else {
                println!("=== Statutory GST Return Summary ===");
                println!("Return:         {}", gst.return_type);
                println!("HSN Code:       {}", gst.hsn_code);
                println!("Description:    {}", gst.description);
                println!("Taxable Value:  ₹{:.2}", gst.taxable_value);
                println!("CGST Rate:      {:.1}%", gst.cgst_rate);
                println!("SGST Rate:      {:.1}%", gst.sgst_rate);
                println!("Total Tax:      ₹{:.2}", gst.total_tax);
            }
        }
        Commands::Audit => {
            let items = generate_checklist("standard");
            if args.json {
                println!("{}", serde_json::to_string_pretty(&items).unwrap());
            } else {
                println!("=== Hospital Quality Accreditation Standards ===");
                for a in &items {
                    println!("  [{}] {:<8} - {:<32} : {}", a.chapter, a.standard_code, a.department, if a.compliant { "PASS" } else { "FAIL" });
                }
            }
        }
    }
}
