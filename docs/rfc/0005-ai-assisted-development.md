# RFC 0005: AI-assisted development

- Status: Draft
- Author: Kayra
- Date: 2026-12-14

## Summary

Yersu starts as a one-person project, and a large part of development is done with AI agents. This RFC defines the
roles (Kayra, Claude Code, Qwen Code), how work is split, the protocol for delegating work to Qwen, and the safety
boundaries.

## Motivation

- Agents are fast, but left unchecked they can produce inconsistent architecture, invented facts and actions that are
  hard to undo.
- If a large, expensive model (Claude) does everything, context and tokens are wasted. A cheaper worker model (Qwen)
  does the bulk work; the expensive model plans and reviews.
- The project owner is learning. The process must keep decisions and lessons in writing.

## Design

### Roles

| Role | Who | Responsibility |
|---|---|---|
| Product owner | Kayra | Decides, approves, learns. Only Kayra approves pushes, deletions and writes to external services. |
| Orchestrator | Claude Code | Planning, architecture, RFCs, schemas, task definitions, review, tests/lint, commits. |
| Worker | Qwen Code (`qwen` CLI, headless) | Bulk code, boilerplate, tests, refactors, translation, data conversion, long drafts. |

Shared rules live in `AGENTS.md`, role rules in `CLAUDE.md` and `QWEN.md`, step-by-step guides under
`.claude/skills/`.

### What is delegated, what is not

Delegated: clearly defined, checkable, high-volume work.

Not delegated:
- Small tasks (writing the task file takes longer than the task).
- Sensitive work: agent instructions, settings, secrets, security.
- Architectural decisions: schemas, dependency direction, the final text of RFCs.
- Documents that define the rules Qwen follows (including this RFC, also when translating it).

Example (Phase 0.5): the CONTRIBUTING.md and packs/README.md drafts were not delegated because they were tightly
coupled to the schemas and the RFC process; the task file would have been almost as long as the documents.

### Delegation protocol

1. **Pre-flight (once per session):** verify the flags with `qwen --help` and test authentication with a short ping.
   If it fails, stop and tell Kayra. (Note: in qwen 0.30, `-p` is deprecated; the prompt is a positional argument.)
2. **Task file:** `.ai/tasks/NNN-short-name.md`. Sections: goal, files to read, files that may be touched, acceptance
   criteria, checks to run, prohibitions.
3. **Run:** `scripts/qwen-task.sh .ai/tasks/NNN-short-name.md`. The script runs Qwen with `--approval-mode auto-edit`
   (it may edit files but cannot run shell commands), appends the output to `.ai/runs/NNN.log` and returns Qwen's
   exit code. `.ai/runs/` is not committed.
4. **Review:** the orchestrator compares the touched files (`git status` / `git diff`) with the task file, then runs
   `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test`. It accepts the work or sends it back with
   correction notes. At most 2 rounds; after that the orchestrator fixes it itself.
5. **Record:** an entry in `.ai/delegation-log.md` with the task, result, number of rounds and the lesson learned.

To make review easier, the orchestrator stages the existing changes before running Qwen, so the files Qwen touches
stand out.

### Safety boundaries

- Qwen never commits or pushes and never touches `.claude/`, `AGENTS.md`, `CLAUDE.md`, `QWEN.md`, `.env` or secrets.
- `auto-edit` mode disables shell access; checks always run on the orchestrator's side.
- Claude Code's permissions live in `.claude/settings.json`: reading `.env` and `rm -rf` are denied, `git push`
  always asks.
- Push, deletion and writes to external services require Kayra's approval every time.
- Agent output is reviewed like human code; "an agent wrote it" is never a reason to accept it.

### AI in community contributions

Contributors may use AI. Conditions: the contributor has read and understood the output, the tests pass, and in packs
every fact rests on a real, checked source. Sources or links produced by an agent are not accepted unverified.

## Alternatives

- **A single agent (Claude only):** simpler, but context and cost grow quickly on high-volume work.
- **Agents committing directly:** faster, but review is skipped and undoing mistakes gets harder.
- **Qwen in `yolo` mode:** Qwen could run its own tests, but shell access is risky, and the orchestrator runs the
  checks anyway.

## Open questions

- Should Qwen be allowed to run a safe list of commands (such as `cargo check` and `cargo fmt`)?
- How do we measure the cost/benefit of delegation (rounds, correction rate)?
- Can local Ollama models also act as workers?
