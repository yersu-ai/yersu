# ml/: data and model pipeline (Python)

Offline Python work that lives outside the Rust core. Managed with [uv](https://docs.astral.sh/uv/).

| Module | Purpose | Status |
|---|---|---|
| `ingest/` | Collects and parses sources, produces draft facts for human review. Does not write to packs directly. | Empty |
| `finetune/` | LoRA training for the `yersu-<domain>-<size>` family. The last step of the roadmap. | Empty |

```sh
cd ml
uv sync                      # sets up .venv (Python 3.12, pinned via .python-version)
uv run python -m ingest      # after the module is added
```

- Pinned to Python 3.12 because it is the version with the widest support among ML libraries (MLX, PyTorch).
- Before adding a heavy dependency (torch, mlx, transformers), consider the memory impact ([RFC-0002](../docs/rfc/0002-architecture.md)).
  Training and parsing do not have to run at the same time as the agent.
- `uv.lock` is committed; CI runs `uv sync --locked`.

Who contributes: people interested in data and ML. Each module has its own README.
