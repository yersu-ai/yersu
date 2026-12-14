# scripts/: helper scripts

| Script | What it does |
|---|---|
| `qwen-task.sh` | Feeds the `.ai/tasks/NNN-*.md` task file to Qwen Code (headless), appends the output to `.ai/runs/NNN.log`, preserves Qwen's exit code. |

```sh
scripts/qwen-task.sh .ai/tasks/001-example.md
QWEN_MODEL=... scripts/qwen-task.sh .ai/tasks/001-example.md    # optional model selection
```

The default approval mode is `auto-edit`: Qwen can edit files but cannot run shell commands. Protocol:
[RFC-0005](../docs/rfc/0005-ai-assisted-development.md).

Who contributes: everyone. Scripts are written in `bash`, with `set -euo pipefail` and a usage description at the top.
