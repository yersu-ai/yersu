#!/usr/bin/env bash
# Hand one task file to Qwen Code (headless) and log the run.
#
# Usage:  scripts/qwen-task.sh .ai/tasks/001-example.md
# Output: .ai/runs/001.log (appended; one header per run)
# Exit:   Qwen's own exit code (2 on usage errors)
#
# Env overrides:
#   QWEN_APPROVAL_MODE  default "auto-edit": Qwen may edit files but cannot run shell commands.
#                       Checks (fmt/clippy/test) are run by the reviewer, not by Qwen.
#   QWEN_MODEL          optional model name passed with -m.
#
# Flags verified against `qwen --help` (qwen 0.30): the prompt is a positional argument
# (-p/--prompt is deprecated), --approval-mode {plan,default,auto-edit,auto,yolo}.
set -euo pipefail

usage() {
  echo "usage: $0 .ai/tasks/NNN-short-name.md" >&2
  exit 2
}

[[ $# -eq 1 ]] || usage
task="$1"
[[ -f "$task" ]] || { echo "error: task file not found: $task" >&2; exit 2; }

name="$(basename "$task")"
if [[ ! "$name" =~ ^([0-9]{3})-.+\.md$ ]]; then
  echo "error: task file must be named NNN-short-name.md, got: $name" >&2
  exit 2
fi
num="${BASH_REMATCH[1]}"

command -v qwen >/dev/null || { echo "error: qwen CLI not found in PATH" >&2; exit 2; }

repo_root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$repo_root"
mkdir -p .ai/runs
log=".ai/runs/${num}.log"

mode="${QWEN_APPROVAL_MODE:-auto-edit}"
args=(--approval-mode "$mode")
[[ -n "${QWEN_MODEL:-}" ]] && args+=(-m "$QWEN_MODEL")

prompt="You are the worker agent in this repo. First read QWEN.md and AGENTS.md and follow them.
Then do the task below. End with the Report section described in QWEN.md.

--- TASK FILE: ${task} ---
$(cat "$task")"

{
  echo "=== run $(date -u +%Y-%m-%dT%H:%M:%SZ) | task=${task} | qwen $(qwen --version 2>/dev/null) | mode=${mode} ==="
} >>"$log"

set +e
qwen "${args[@]}" "$prompt" 2>&1 | tee -a "$log"
status=${PIPESTATUS[0]}
set -e

echo "=== exit ${status} ===" >>"$log"
exit "$status"
