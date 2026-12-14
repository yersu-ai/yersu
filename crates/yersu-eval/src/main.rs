//! Model comparison runner for Yersu.
//!
//! Will read `eval/questions.toml`, run each question against Ollama models
//! through yersu-core and write results under `results/` (gitignored).
//! Does not do: parse TOML or call models yet.

fn main() -> anyhow::Result<()> {
    println!("yersu-eval: model comparison runner (not implemented yet)");
    println!("Usage: yersu-eval <command>");
    println!("Commands:");
    println!("  list                 List eval questions");
    println!("  run --model <name>   Run all questions against one Ollama model");
    Ok(())
}
