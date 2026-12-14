---
name: review-delegated-work
description: Checklist for reviewing work Qwen Code (or any delegated agent) produced, before accepting, correcting or committing it. Use right after a qwen-task.sh run finishes.
---

# Review delegated work

## 1. Scope
- `git status --short --untracked-files=all`: every changed path must be listed under "May touch" in the task file.
- Forbidden paths untouched: `.claude/`, `AGENTS.md`, `CLAUDE.md`, `QWEN.md`, `.env`, `.ai/delegation-log.md`.
- Read the run's `## Report` in `.ai/runs/NNN.log`: assumptions and open questions.

## 2. Mechanical checks
```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
grep -rn 'todo!\|unimplemented!' crates/ || true
grep -rn '—' docs/ packs/ *.md || true          # no em dash in docs
```
Plus `(cd ml && uv sync --locked)` when `ml/` changed.

## 3. Read the diff
- Matches the spec: names, signatures, dependency edges (`cargo tree -e normal --workspace` / Cargo.toml files).
- No invented facts, links, prices, numbers, sources. No new dependencies outside the task.
- No `unwrap`/`expect` outside tests; `//!` header present on crate roots.
- Rust types and `schemas/*.json` still agree.
- Docs: plain English (Turkish only for proper names), consistent with RFCs, no contradictions with other docs.

## 4. Decide
- Small issues: fix yourself, note in the log.
- Larger issues: write `.ai/tasks/NNN-short-name-r2.md` with precise correction notes and rerun. Max 2 rounds total.
- Then log in `.ai/delegation-log.md` and commit (Conventional Commits; never push without asking Kayra).
