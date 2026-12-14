# crates/: Rust workspace

The core of Yersu. Detailed architecture: [RFC-0002](../docs/rfc/0002-architecture.md). Rules: `.claude/skills/rust-conventions/SKILL.md`.

| Crate | Kind | One-liner |
|---|---|---|
| `yersu-types` | lib | The dictionary everyone shares: the `Tool` trait, source (`Source`) and error types. |
| `yersu-tools` | lib | The agent's tools: climate, sun hours, product search, link checking. |
| `yersu-bitig` | lib | Knowledge base (bitig, Old Turkic for "inscription, book"): loads packs, searches them, provides the `knowledge_search` tool. |
| `yersu-tamga` | lib | Grow log (tamga, "stamp, mark"): event types and entries. |
| `yersu-core` | lib | Agent loop: tool registry, conversation state, model client, URL guard. |
| `yersu-cli` | bin `yersu` | Terminal interface for developers (`yersu chat`). |
| `yersu-telegram` | bin | Telegram interface. |
| `yersu-eval` | bin | Compares models using `eval/questions.toml`. |

The dependency direction is one-way: `types` ← `tools`, `bitig`, `tamga` ← `core` ← `cli`, `telegram`, `eval`.
`tools`, `bitig`, `tamga` must never depend on `core`.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Who contributes: Rust developers. For a new crate or a heavy dependency, an RFC first.
