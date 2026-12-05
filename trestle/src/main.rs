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

    /// Re-launch elevated first. Sixteen of the fifty commands need it
    #[arg(long, global = true)]
    elevate: bool,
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

    /// Check what the tools need before you find out the hard way
    Doctor,

    /// Run a tool: trestle <tool> <command> [flags]
    #[command(external_subcommand)]
    Tool(Vec<String>),
}

#[derive(Serialize, Debug)]
struct Check {
    name: String,
    state: String,
    detail: String,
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


/// Look for the things that make a tool fail, before it fails.
///
/// Every item here has cost somebody an afternoon: a tool that needs an
/// Administrator prompt, a `tar.exe` that predates Windows 10 1803, a rule set
/// that was never downloaded, a reboot that is already pending.
fn doctor(json: bool) -> i32 {
    let here = home();
    let mut checks: Vec<Check> = Vec::new();
    let mut failed = 0usize;

    let mut add = |name: &str, state: &str, detail: String, fatal: bool| {
        if fatal && state == "missing" {
            failed += 1;
        }
        checks.push(Check { name: name.to_string(), state: state.to_string(), detail });
    };

    // The tools this binary dispatches to.
    let absent: Vec<&str> = TOOLS
        .iter()
        .copied()
        .filter(|t| !here.join(format!("{}.exe", t)).exists())
        .collect();
    if absent.is_empty() {
        add("tool binaries", "ok", format!("all 12 beside {}", here.display()), true);
    } else {
        add("tool binaries", "missing", format!("not found: {}", absent.join(", ")), true);
    }

    // Elevated?
    if common_ui::is_elevated() {
        add("elevated", "ok", "16 of the 50 commands need it".into(), false);
    } else {
        add("elevated", "warn", "not elevated; 16 commands will refuse. Add --elevate to any of them".into(), false);
    }

    // Windows tools the commands shell out to.
    for (exe, why) in [
        ("tar.exe", "unveil reads zip and tar with it"),
        ("dism.exe", "servant services the component store with it"),
        ("powershell.exe", "purge, servant and vanish update use it"),
        ("bcdedit.exe", "ignite edits boot configuration with it"),
    ] {
        match Command::new("where").arg(exe).output() {
            Ok(out) if out.status.success() => add(exe, "ok", why.into(), false),
            _ => add(exe, "missing", format!("not on PATH — {}", why), false),
        }
    }

    // Rule databases.
    for name in ["Winapp2.ini", "Winapp3.ini"] {
        let p = here.join("databases").join(name);
        if p.exists() {
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            let entries = text.lines().filter(|l| l.trim_start().starts_with('[')).count();
            add(name, "ok", format!("{} sections at {}", entries, p.display()), false);
        } else {
            add(name, "warn", "not downloaded; run 'vanish update'".into(), false);
        }
    }

    // A reboot already waiting changes what several commands will do.
    if Path::new("C:\\Windows\\WinSxS\\pending.xml").exists() {
        add("pending reboot", "warn", "a servicing operation is waiting for a restart".into(), false);
    } else {
        add("pending reboot", "ok", "nothing waiting".into(), false);
    }

    if json {
        println!("{}", serde_json::to_string_pretty(&checks).unwrap());
    } else {
        println!("trestle doctor");
        println!();
        for c in &checks {
            let mark = match c.state.as_str() {
                "ok" => "ok     ",
                "warn" => "warn   ",
                _ => "missing",
            };
            println!("  {}  {:<16} {}", mark, c.name, c.detail);
        }
        println!();
        if failed == 0 {
            println!("Nothing essential is missing.");
        } else {
            println!("{} essential check(s) failed.", failed);
        }
    }

    if failed > 0 { 1 } else { 0 }
}

fn main() {
    let cli = Cli::parse();

    // One UAC prompt for the whole launcher, instead of each tool saying
    // "re-run from an Administrator terminal" and leaving it there.
    if cli.elevate && !common_ui::is_elevated() {
        // Pass everything through except the flag itself, or the new process
        // would ask to elevate again and loop.
        let forwarded: Vec<String> = std::env::args()
            .skip(1)
            .filter(|a| a != "--elevate")
            .collect();
        match common_ui::relaunch_elevated(&forwarded) {
            Ok(()) => {
                println!("Elevation requested. Approve the Windows prompt to continue.");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }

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
            println!("  trestle doctor             check what the tools need");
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
        Some(Commands::Doctor) => doctor(cli.json),
        Some(Commands::Tool(args)) => run_tool(&args),
    };

    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_has_fifty_commands() {
        // `trestle ops` is only useful if it agrees with the matrix. If the
        // table format changes, this fails instead of the command silently
        // printing nothing.
        let ops = parse_ops();
        assert_eq!(ops.len(), 50, "expected 50 commands, parsed {}", ops.len());
    }

    #[test]
    fn every_tool_appears() {
        let ops = parse_ops();
        for tool in TOOLS {
            assert!(
                ops.iter().any(|o| o.tool == tool),
                "{} has no commands in the manifest",
                tool
            );
        }
    }

    #[test]
    fn only_the_five_known_states_appear() {
        for op in parse_ops() {
            assert!(
                matches!(op.state.as_str(), "works" | "elevation" | "partial" | "static" | "refuses"),
                "{} {} has an unknown state: {}",
                op.tool,
                op.command,
                op.state
            );
        }
    }

    #[test]
    fn the_refusing_commands_are_known() {
        let refusing: Vec<String> = parse_ops()
            .into_iter()
            .filter(|o| o.state == "refuses")
            .map(|o| format!("{}.{}", o.tool, o.command))
            .collect();
        assert_eq!(refusing, vec!["ignite.burn".to_string()]);
    }
}
