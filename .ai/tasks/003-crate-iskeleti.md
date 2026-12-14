# 003: Cargo workspace and crate skeletons

## Goal
Create a compiling, empty-but-meaningful Rust workspace with 8 crates. **No business logic.**
Only types, traits and trivially simple bodies (no `todo!()`, no `unimplemented!()`, no `unwrap()` outside tests).
Code and comments in English. Each crate root (`lib.rs` / `main.rs`) starts with a `//!` doc block with two
short sections: what this crate does, and what it does NOT do.

## Read
- AGENTS.md, QWEN.md
- schemas/sources.schema.json, schemas/pack.schema.json, schemas/tamga.schema.json (Rust types must match them)

## May touch (all new)
- Cargo.toml (workspace root)
- rust-toolchain.toml
- crates/*/Cargo.toml, crates/*/src/**/*.rs

Do NOT create README files (the reviewer writes them). Do NOT touch anything else.

## Root files

`rust-toolchain.toml`:
```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```

`Cargo.toml`:
```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.0.0"
edition = "2024"
rust-version = "1.85"
license = "Apache-2.0"
repository = "https://github.com/yersu-ai/yersu"
publish = false

[workspace.dependencies]
# internal
yersu-types = { path = "crates/yersu-types" }
yersu-tools = { path = "crates/yersu-tools" }
yersu-bitig = { path = "crates/yersu-bitig" }
yersu-tamga = { path = "crates/yersu-tamga" }
yersu-core = { path = "crates/yersu-core" }
# external
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "warn"
expect_used = "warn"
```
Every crate `Cargo.toml` uses `version.workspace = true`, `edition.workspace = true`, `rust-version.workspace = true`,
`license.workspace = true`, `repository.workspace = true`, `publish.workspace = true`, a one-line `description`,
`[lints] workspace = true`, and only `{ workspace = true }` dependencies.
Tests may use `unwrap()`: put `#[allow(clippy::unwrap_used)]` on each `mod tests`.

## Dependency graph (exact; no other internal edges)
| crate | kind | deps | dev-deps |
|---|---|---|---|
| yersu-types | lib | serde, serde_json, thiserror | |
| yersu-tools | lib | yersu-types, serde_json | |
| yersu-bitig | lib | yersu-types, serde, serde_json | |
| yersu-tamga | lib | serde, thiserror | serde_json |
| yersu-core | lib | yersu-types, yersu-tools, yersu-bitig, yersu-tamga, serde, serde_json, thiserror | |
| yersu-cli | bin, `[[bin]] name = "yersu"` | yersu-core, anyhow | |
| yersu-telegram | bin | yersu-core, anyhow | |
| yersu-eval | bin | yersu-core, anyhow | |

## yersu-types (`src/lib.rs`, `src/tool.rs`, `src/source.rs`)
Shared vocabulary. Does not perform I/O.
- `source.rs`, matching `schemas/sources.schema.json`:
  - `enum LicenseTier { Open, FreeCopyrighted, Paywalled }`, serde `rename_all = "snake_case"`,
    derive `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize`.
  - `struct Source { id: String, title: String, url: Option<String>, license_tier: LicenseTier, license: Option<String>,
    publisher: Option<String>, authors: Vec<String>, year: Option<u16>, accessed: String, notes: Option<String> }`.
    `accessed` is `YYYY-MM-DD` (no date crate yet; say so in a doc comment).
    Options: `#[serde(default, skip_serializing_if = "Option::is_none")]`; `authors`: `#[serde(default, skip_serializing_if = "Vec::is_empty")]`.
    `#[serde(deny_unknown_fields)]`. Derive `Debug, Clone, PartialEq, Serialize, Deserialize`.
  - `struct SourceList { schema_version: u32, sources: Vec<Source> }` with `deny_unknown_fields`.
- `tool.rs`:
  - `struct ToolSpec { name: String, description: String, parameters: serde_json::Value }`
    (`parameters` is a JSON Schema object for the arguments). Derive `Debug, Clone, Serialize, Deserialize`.
  - `struct ToolOutput { content: serde_json::Value, sources: Vec<Source> }` with doc comment:
    "URLs the agent may show to the user must come from `sources` of some ToolOutput."
  - `#[derive(Debug, thiserror::Error)] enum ToolError { #[error("invalid arguments: {0}")] InvalidArguments(String),
    #[error("tool not available: {0}")] Unavailable(String), #[error("tool failed: {0}")] Failed(String) }`
  - `trait Tool: Send + Sync { fn spec(&self) -> ToolSpec; fn call(&self, args: serde_json::Value) -> Result<ToolOutput, ToolError>; }`
    Doc comment: synchronous for now; async design is an open question in RFC-0002.
- `lib.rs`: `pub mod source; pub mod tool;` and `pub use` of all public items.
- Test: every `LicenseTier` variant serialises to a value listed in `$defs.license_tier.enum` of
  `include_str!("../../../schemas/sources.schema.json")`, and the counts are equal.

## yersu-tools (`src/lib.rs` + one module per tool)
Tool implementations. Never depends on yersu-core.
Modules and structs (unit structs, `#[derive(Debug, Default)]`), each `impl yersu_types::Tool`:
| module | struct | tool name | purpose (for description) |
|---|---|---|---|
| climate | `Climate` | `climate` | climate and forecast for a location (Open-Meteo) |
| sun_hours | `SunHours` | `sun_hours` | daily direct sun hours for a balcony from location and facing |
| product_search | `ProductSearch` | `product_search` | search products via a local SearXNG instance |
| link_check | `LinkCheck` | `link_check` | verify a URL is reachable and matches the product |
`spec()` returns the name, an English description, and a minimal JSON Schema for parameters built with
`serde_json::json!` (climate: `latitude`, `longitude` numbers; sun_hours: `latitude`, `longitude`, `facing` string enum
`["n","ne","e","se","s","sw","w","nw"]`; product_search: `query` string; link_check: `url` string).
`call()` returns `Err(ToolError::Unavailable("<name> is not implemented yet".into()))`.
`pub fn all() -> Vec<Box<dyn Tool>>` returns all four.
Test: `all()` has 4 tools with unique names.

## yersu-bitig (`src/lib.rs`, `src/pack.rs`, `src/search.rs`)
Knowledge base / RAG over packs. Does not run the agent loop; no vector DB yet (LanceDB later, see RFC-0002).
- `pack.rs`, matching `schemas/pack.schema.json`:
  - `enum PackCategory { Ekin, Hayvan }` (`rename_all = "lowercase"`), `enum PackStatus { Draft, Review, Approved }` (`rename_all = "lowercase"`).
  - `struct PackNames { tr: String, en: Option<String>, scientific: Option<String> }`
  - `struct Fact { id: String, topic: String, statement: String, sources: Vec<String>, #[serde(default)] sensitive: bool }`
  - `struct Pack { schema_version: u32, id: String, category: PackCategory, names: PackNames, status: PackStatus, summary: Option<String>, facts: Vec<Fact> }`
  - `impl Pack { pub fn key(&self) -> String }` returns `"<category>/<id>"`, e.g. `"ekin/domates"`.
  - Same serde conventions as yersu-types (`deny_unknown_fields`, skip `None`).
- `search.rs`:
  - `struct Passage { pack: String, fact_id: String, text: String, sources: Vec<String>, score: f32 }`
  - `#[derive(Debug, Default)] struct KnowledgeBase { packs: Vec<Pack> }` with `new()`, `add_pack(&mut self, Pack)`,
    `packs(&self) -> &[Pack]`, `search(&self, query: &str, limit: usize) -> Vec<Passage>` returning an empty Vec
    (doc: retrieval not implemented yet).
  - `struct KnowledgeSearch` implementing `yersu_types::Tool`, name `knowledge_search`, param `query` string;
    `call()` returns `Unavailable`. (This shows why the Tool trait lives in yersu-types: bitig can offer a tool without
    depending on tools or core.)
- Tests: `key()` gives `"ekin/domates"`; `PackCategory` and `PackStatus` variants serialise to exactly the
  enums in `include_str!("../../../schemas/pack.schema.json")` (`properties.category.enum`, `properties.status.enum`).

## yersu-tamga (`src/lib.rs`, `src/entry.rs`, `src/journal.rs`)
Grow-log types and storage. Does not call models or tools.
- `entry.rs`, matching `schemas/tamga.schema.json`:
  - `#[serde(tag = "type", rename_all = "snake_case")] enum Event` with struct variants:
    `Sowing { variety: Option<String>, quantity: Option<u32> }`, `Transplanting { container: Option<String> }`,
    `Watering { amount_ml: Option<f64> }`, `Fertilizing { product: Option<String> }`, `Pruning { part: Option<String> }`,
    `Observation { text: String, tags: Vec<String>, photo: Option<String> }`,
    `Harvest { quantity: Option<u32>, weight_g: Option<f64> }`.
    Every `Option` field: `#[serde(default, skip_serializing_if = "Option::is_none")]`;
    `tags`: `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. Derive `Debug, Clone, PartialEq, Serialize, Deserialize`.
  - `struct Entry { schema_version: u32, id: String, subject: String, pack: Option<String>, recorded_at: String, event: Event, note: Option<String> }`
    (`recorded_at`: RFC 3339 string; no date crate yet). `deny_unknown_fields`.
- `journal.rs`:
  - `#[derive(Debug, thiserror::Error)] enum JournalError { #[error("duplicate entry id: {0}")] DuplicateId(String) }`
  - `#[derive(Debug, Default)] struct Journal { entries: Vec<Entry> }` (in memory; doc: persistent storage later)
    with `new()`, `append(&mut self, Entry) -> Result<(), JournalError>` (rejects duplicate id), `entries(&self) -> &[Entry]`,
    `for_subject(&self, subject: &str) -> impl Iterator<Item = &Entry>`.
- Tests: (1) a JSON entry string with a `watering` event round-trips through serde; (2) the set of serialised
  `type` values of one instance of every `Event` variant equals the set of `$defs.event.oneOf[*].properties.type.const`
  in `include_str!("../../../schemas/tamga.schema.json")`; (3) duplicate id is rejected.

## yersu-core (`src/lib.rs`, `src/registry.rs`, `src/message.rs`, `src/model.rs`, `src/agent.rs`)
Agent loop, tool registry, conversation state. Does not implement tools, retrieval or UIs.
- `registry.rs`: `#[derive(Default)] struct ToolRegistry { tools: Vec<Box<dyn Tool>> }` with `new()`,
  `with_defaults()` (all of `yersu_tools::all()` plus `yersu_bitig::search::KnowledgeSearch`), `register(&mut self, Box<dyn Tool>)`,
  `get(&self, name: &str) -> Option<&dyn Tool>`, `specs(&self) -> Vec<ToolSpec>`, `len()`, `is_empty()`.
  Implement `Debug` manually (print the tool names).
- `message.rs`: `enum Role { System, User, Assistant, Tool }` (serde `rename_all = "lowercase"`),
  `struct Message { role: Role, content: String }` with constructor `Message::new(role, content)`.
- `model.rs`: `struct ModelReply { content: String, tool_calls: Vec<ToolCall> }`, `struct ToolCall { name: String, arguments: serde_json::Value }`
  `trait ModelClient { fn chat(&self, messages: &[Message], tools: &[ToolSpec]) -> Result<ModelReply, CoreError>; }`
  Doc: the Ollama client comes in Faz 1.
- `agent.rs`:
  - `#[derive(Debug, thiserror::Error)] enum CoreError { #[error("model error: {0}")] Model(String), #[error(transparent)] Tool(#[from] ToolError) }`
  - `struct State { messages: Vec<Message>, allowed_urls: std::collections::BTreeSet<String>, journal: yersu_tamga::Journal }`
    with doc: `allowed_urls` collects URLs from tool output sources; the answer guard (Faz 1+) rejects any other URL.
    `State::record_tool_output(&mut self, out: &ToolOutput)` inserts every `source.url` that is `Some`.
  - `struct Agent { registry: ToolRegistry, state: State }` with `new(registry)`, `registry()`, `state()`,
    `handle(&mut self, user_input: &str) -> Result<String, CoreError>`: pushes the user message and returns the fixed
    string `"Yersu is not connected to a model yet."` (no model call yet).
- Root `lib.rs` re-exports `Agent, State, CoreError, ToolRegistry, Message, Role, ModelClient, ModelReply, ToolCall`.
- Tests: `with_defaults()` has 5 tools; `record_tool_output` collects a URL; `handle` appends a user message.

## yersu-cli (`src/main.rs`, binary `yersu`)
Developer terminal UI. Hand-parse `std::env::args()` (no clap yet):
- `yersu chat`: build `Agent::new(ToolRegistry::with_defaults())`, print one line explaining chat is not implemented
  yet and how many tools are registered, exit 0.
- `yersu --help` / `-h` / no args: print usage, exit 0. Unknown command: usage to stderr, exit code 2
  (`std::process::ExitCode`). `fn main() -> anyhow::Result<std::process::ExitCode>`.

## yersu-telegram (`src/main.rs`)
Prints that the Telegram interface is not implemented yet (doc: bot token will come from env `YERSU_TELEGRAM_TOKEN`,
never from files in the repo); builds an `Agent` to prove the dependency; exit 0.

## yersu-eval (`src/main.rs`)
Model comparison runner. Doc: will read `eval/questions.toml`, run each question against Ollama models through
yersu-core, write results under `results/` (gitignored). For now: prints usage and planned subcommands
(`list`, `run --model <name>`) and exits 0. No TOML parsing yet.

## Acceptance criteria
- `cargo build --workspace` compiles; `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean;
  `cargo test --workspace` passes. (You cannot run commands; write code carefully so these pass.)
- Internal dependency edges exactly as in the table. `tools`, `bitig`, `tamga` never depend on `yersu-core`.
- No `todo!`, `unimplemented!`, `unwrap`/`expect` outside tests. Every crate root has the `//!` doc block.

## Forbidden
- Touching files outside "May touch"; adding crates not listed; git commands; README files.
