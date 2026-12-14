//! Developer terminal UI for Yersu.
//!
//! Does not do: run a real chat loop yet; no argument parser crate (args are hand-parsed).

use std::process::ExitCode;

use yersu_core::{Agent, ToolRegistry};

const USAGE: &str = "\
Usage: yersu <command>

Commands:
  chat         Start a chat session (not implemented yet)
  --help, -h   Show this help
";

fn main() -> anyhow::Result<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("--help" | "-h") => {
            print!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        Some("chat") => {
            let agent = Agent::new(ToolRegistry::with_defaults());
            println!(
                "Chat is not implemented yet. {} tools are registered.",
                agent.registry().len()
            );
            Ok(ExitCode::SUCCESS)
        }
        Some(_) => {
            eprint!("{USAGE}");
            Ok(ExitCode::from(2))
        }
    }
}
