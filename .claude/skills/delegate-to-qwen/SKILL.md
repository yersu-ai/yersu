---
name: delegate-to-qwen
description: Hand a well-defined, bulky task (boilerplate, tests, refactors, translation, data conversion, long doc drafts) to Qwen Code via a task file and scripts/qwen-task.sh. Use before delegating any work to Qwen.
---

# Delegate to Qwen

Protocol: `docs/rfc/0005-ai-assisted-development.md`. Worker rules: `QWEN.md`.

## 1. Decide
Delegate only if all hold: the output is checkable, the scope is clear, and writing the task file is clearly cheaper
than doing the work. Never delegate: agent instructions, settings, secrets, schemas, dependency direction, final RFC text.

## 2. Pre-flight (once per session)
```sh
qwen --help | grep -E 'approval-mode|prompt'   # flags still as scripts/qwen-task.sh expects?
qwen --approval-mode plan "ping. Sadece 'pong' yaz."
```
If either fails, stop and tell Kayra.

## 3. Write `.ai/tasks/NNN-short-name.md`
Next free number (`ls .ai/tasks`). Template:

```markdown
# NNN: Title

## Goal
What and why, in 2-5 sentences. Exact types/signatures if code.

## Read
- AGENTS.md, QWEN.md
- ...

## May touch
- exact paths (globs only if unavoidable)

## Spec
Details: names, signatures, dependency edges, conventions, examples.

## Acceptance criteria
- concrete, checkable bullets

## Checks (run by reviewer)
- cargo fmt --all --check / cargo clippy --workspace --all-targets -- -D warnings / cargo test --workspace

## Forbidden
- files outside "May touch", git commands, new dependencies not listed, inventing facts/links/numbers
```
Write one consistent spec. Contradictions in the task file become bugs in the output.

## 4. Run
```sh
git add -A                       # baseline, so Qwen's changes stand out
scripts/qwen-task.sh .ai/tasks/NNN-short-name.md     # use run_in_background for long tasks
```
Log: `.ai/runs/NNN.log` (gitignored). Independent tasks touching disjoint files may run in parallel.

## 5. Review
Use the `review-delegated-work` skill. Max 2 correction rounds (new task file `NNN-short-name-r2.md`), then fix it yourself.

## 6. Log
Append to `.ai/delegation-log.md`: date, task, result (accepted / accepted with fixes / redone), rounds, what you fixed, lesson.
