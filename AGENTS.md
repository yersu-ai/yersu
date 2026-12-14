# AGENTS.md

Common rules for every AI agent (Claude Code, Qwen Code, others) working in this repo.
Role-specific files: `CLAUDE.md` (orchestrator), `QWEN.md` (worker).

## Project

Yersu is a fully local, open-source farming assistant/agent (Apache-2.0).
First target: balcony tomatoes. Models run locally via Ollama on an Apple M2 Pro with 16 GB RAM.
Architecture: `docs/rfc/0002-architecture.md`. Vision: `docs/rfc/0001-vision.md`.

## Layout

| Path | What |
|---|---|
| `crates/yersu-types` | Shared types: `Tool` trait, `Source`, errors. Leaf crate. |
| `crates/yersu-core` | Agent loop, tool registry, conversation state. |
| `crates/yersu-tools` | Tools: climate, sun hours, product search, link check. |
| `crates/yersu-bitig` | Knowledge base / RAG, pack loading. |
| `crates/yersu-tamga` | Grow-log (journal) types and storage. |
| `crates/yersu-telegram`, `crates/yersu-cli` | User interfaces (binaries). |
| `crates/yersu-eval` | Model comparison (binary). |
| `packs/` | Sourced knowledge packs (YAML). |
| `schemas/` | JSON Schemas shared by Rust and Python. |
| `ml/` | Python (uv): ingestion, fine-tuning. |
| `eval/` | Eval questions (`questions.toml`). |
| `docs/rfc/` | RFCs. |
| `.ai/` | Delegation tasks, run logs, delegation log. |

Dependency direction (no cycles): `types` <- `tools`, `bitig`, `tamga` <- `core` <- `cli`, `telegram`, `eval`.
`tools`, `bitig`, `tamga` must never depend on `core`.

## Hard rules (product)

1. Knowledge comes from RAG (packs) and tools, with sources. Never invent facts.
2. Never fabricate links, prices or numbers. A URL not present in a tool result must not appear in output.
3. Health topics (medicine doses etc.): no exact numbers; refer to an expert.
4. Memory budget matters: 16 GB shared with the model. Justify every new heavy dependency.

## Code style

- Rust edition 2024, stable toolchain. Libraries use `thiserror`; binaries use `anyhow`.
- Workspace dependencies only (`dep = { workspace = true }`); add new ones to the root `Cargo.toml`.
- Every crate root starts with a `//!` doc: what the crate does and what it does not do.
- Identifiers, schema keys, enum values and pack directories/ids (`crop/tomato`) in English.
- Yersu is international: never assume one country, climate or language. User-facing answers use the user's language.
- No `unwrap()`/`expect()` outside tests and `main` setup. No `todo!()` in committed code.
- Rust types and `schemas/*.json` must stay in sync; change both in the same commit.
- Language: all documentation, comments, RFCs and READMEs in English. Turkish only for proper names
  (Yersu, Yer-Sub, bitig, tamga, imece). User input in eval prompts, tests and non-English pack facts (`lang`)
  may be in any language.
- Do not use the em dash character in docs; use commas, colons or parentheses.

## Checks (must pass before handing work back)

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd ml && uv sync --locked)
```

## Never

- Commit, push, or rewrite git history (only the orchestrator commits, after review).
- Edit `.claude/`, `AGENTS.md`, `CLAUDE.md`, `QWEN.md`, `.env` or anything secret-like.
- Run `rm -rf`, write to external services, or download large models without approval.
- Add sources whose license tier forbids it (see `docs/rfc/0004-data-and-sources.md`).
