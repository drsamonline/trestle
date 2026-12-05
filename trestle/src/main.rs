//! The single entry point.
//!
//! `trestle <tool> <command>` runs the binary for that tool, which ships beside
//! this one. The work stays in the twelve crates; this binary only finds the
//! right one, passes the arguments through untouched and returns its exit code.
//!
//! Keeping the dispatch here rather than reimplementing fifty command handlers
//! means the output a tool prints and the output `trestle` prints can never
//! disagree — they are the same process.

use clap::{Parser, Subcommand};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The command table, read at compile time from the document the site and the
/// audit script also read. One source, three consumers.
const MATRIX: &str = include_str!("../../docs/CAPABILITY-MATRIX.md");

const TOOLS: [&str; 12] = [
    "frame", "ignite", "medix", "purge", "servant", "sonar",
    "swift", "titan", "trim", "unveil", "uproot", "vanish",
];

#[derive(Parser, Debug)]
#[command(
    name = "trestle",
    version,
    about = "One entry point for the twelve tools",
    long_about = "One entry point for the twelve tools.\n\n  trestle <tool> <command> [flags]\n  trestle ops            every command, with its state\n  trestle <tool> --help  the tool's own help\n\nThe tools themselves are separate binaries in the same folder."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Output in structured JSON
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Every command across the twelve tools, with its state
    Ops {
        /// Only this tool
        #[arg(short, long)]
        tool: Option<String>,

        /// Only commands in this state (works, elevation, static, refuses)
        #[arg(short, long)]
        state: Option<String>,
    },

    /// Run a tool: trestle <tool> <command> [flags]
    #[command(external_subcommand)]
    Tool(Vec<String>),
}

#[derive(Serialize, Debug)]
struct Op {
    tool: String,
    command: String,
    state: String,
}

/// Read `tool.command` rows and their state out of the capability matrix.
fn parse_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    for line in MATRIX.lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(|c| c.trim()).collect();
        if cells.len() < 2 {
            continue;
        }
        let first = cells[0].trim_matches('`');
        let state = cells[cells.len() - 1].trim_matches('`').to_lowercase();
        if !matches!(state.as_str(), "works" | "elevation" | "partial" | "static" | "refuses") {
            continue;
        }
        if let Some((tool, command)) = first.split_once('.') {
            if TOOLS.contains(&tool) {
                ops.push(Op {
                    tool: tool.to_string(),
                    command: command.to_string(),
                    state,
                });
            }
        }
    }
    ops
}

/// The folder this binary is in, where the tool binaries live.
fn home() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn run_tool(args: &[String]) -> i32 {
    let name = args[0].to_lowercase();
    if !TOOLS.contains(&name.as_str()) {
        eprintln!("error: '{}' is not one of the twelve tools.", args[0]);
        eprintln!();
        eprintln!("  {}", TOOLS.join("  "));
        eprintln!();
        eprintln!("Run 'trestle' with no arguments for the list, or 'trestle ops' for every command.");
        return 2;
    }

    let exe = home().join(format!("{}.exe", name));
    if !exe.exists() {
        eprintln!("error: {} is not in {}.", exe.file_name().unwrap().to_string_lossy(), home().display());
        eprintln!();
        eprintln!("The tools ship beside this binary. If you moved trestle.exe on its own,");
        eprintln!("put it back next to {} and the rest.", exe.file_name().unwrap().to_string_lossy());
        return 2;
    }

    let status = Command::new(&exe).args(&args[1..]).status();
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("error: could not run {}: {}", exe.display(), e);
            1
        }
    }
}

fn main() {
    let cli = Cli::parse();

    let code = match cli.command {
        None => {
            println!("trestle — one entry point for twelve tools");
            println!();
            for t in TOOLS {
                let count = parse_ops().iter().filter(|o| o.tool == t).count();
                println!("  {:<8} {:>2} commands", t, count);
            }
            println!();
            println!("  trestle <tool> <command>   run one");
            println!("  trestle ops                every command, with its state");
            println!("  trestle <tool> --help      that tool's own help");
            0
        }
        Some(Commands::Ops { tool, state }) => {
            let mut ops = parse_ops();
            if let Some(t) = tool.as_ref() {
                let t = t.to_lowercase();
                ops.retain(|o| o.tool == t);
            }
            if let Some(s) = state.as_ref() {
                let s = s.to_lowercase();
                ops.retain(|o| o.state == s);
            }

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&ops).unwrap());
            } else {
                let mut current = String::new();
                for op in &ops {
                    if op.tool != current {
                        if !current.is_empty() {
                            println!();
                        }
                        current = op.tool.clone();
                        println!("{}", current);
                    }
                    println!("  {:<14} {}", op.command, op.state);
                }
                println!();
                println!("{} commands.", ops.len());
            }
            0
        }
        Some(Commands::Tool(args)) => run_tool(&args),
    };

    std::process::exit(code);
}
