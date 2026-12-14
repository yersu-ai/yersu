---
name: rust-conventions
description: Rust conventions for the Yersu workspace (crate layout, dependency direction, errors with thiserror/anyhow, async, naming, tests). Use before adding or changing Rust code or crates.
---

# Rust conventions

## Workspace
- Crates live in `crates/yersu-*`. New crate = RFC (see `write-rfc`) + row in RFC-0002's crate table.
- Crate `Cargo.toml`: all package fields `*.workspace = true`, `[lints] workspace = true`, deps only `{ workspace = true }`.
  New external dependency goes into root `[workspace.dependencies]` with a one-line reason in the PR. Think about memory.
- Dependency direction (no cycles): `types` <- `tools`, `bitig`, `tamga` <- `core` <- `cli`, `telegram`, `eval`.
  Never make `tools`, `bitig` or `tamga` depend on `core`. Shared types/traits go to `yersu-types`.

## Code
- Every crate root starts with `//!`: what it does, what it does NOT do.
- Errors: libraries define `thiserror` enums (`#[derive(Debug, thiserror::Error)]`), one per module boundary;
  binaries use `anyhow::Result` and `.context(...)`. No `unwrap`/`expect` outside tests (clippy warns).
- No `todo!()`/`unimplemented!()` in committed code; return an error such as `ToolError::Unavailable` instead.
- Async: none yet. When it arrives (RFC-0002 open question): tokio, multi-thread runtime only in binaries,
  libraries stay runtime-agnostic where possible.
- Naming: types `UpperCamelCase`, modules/functions `snake_case`, serde values `snake_case` (or `lowercase` for
  single words). English identifiers and comments; Turkish only for project names (bitig, tamga) and pack ids.
- Serde types that mirror `schemas/*.json`: `deny_unknown_fields`, `Option` fields with
  `#[serde(default, skip_serializing_if = "Option::is_none")]`. Change schema and type in the same commit; keep the
  enum-vs-schema tests passing.

## Tests
- Unit tests in `mod tests` in the same file, `#[allow(clippy::unwrap_used)]` on the module.
- Schema files are read with `include_str!("../../../schemas/<name>.schema.json")`.
- Run: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
