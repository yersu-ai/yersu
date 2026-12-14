//! Telegram interface for Yersu.
//!
//! Does not do: talk to Telegram yet. The bot token will come from the
//! environment variable `YERSU_TELEGRAM_TOKEN`, never from files in the repo.

use yersu_core::{Agent, ToolRegistry};

fn main() -> anyhow::Result<()> {
    let agent = Agent::new(ToolRegistry::with_defaults());
    println!(
        "The Telegram interface is not implemented yet. {} tools are registered.",
        agent.registry().len()
    );
    Ok(())
}
