# RFC 0002: Architecture

- Status: Draft
- Author: Kayra
- Date: 2026-12-14

## Summary

Yersu is a Rust cargo workspace. The core (agent loop, tools, knowledge base, grow log) is written in Rust; the data
and model training pipeline is written in Python (uv). Knowledge comes from sourced YAML packs under `packs/`;
Rust and Python read the same data contract from the JSON Schema files under `schemas/`. Models run locally via
Ollama. This RFC defines the directory layout, the dependency direction between crates, the data flow and the memory
budget.

## Motivation

- The target device is an Apple M2 Pro with 16 GB of unified memory. Most of the memory will go to the language
  model; the application itself must be small and predictable. Rust provides that.
- The ML ecosystem (parsing, embedding experiments, LoRA training) is in Python. A clear boundary separating the two
  languages lets each stay on its strong side.
- Most contributions will be knowledge packs, not code ([RFC-0001](0001-vision.md)). The pack format must be
  validated by a schema, like code.
- Agents and humans should be able to learn what lives where in the repo from a single document.

## Design

### Directory layout

```
yersu/
├── crates/          Rust crates (below)
├── packs/           sourced knowledge packs: packs/<category>/<id>/{pack.yaml,sources.yaml}
├── schemas/         JSON Schema: pack, sources, tamga
├── ml/              Python (uv): ingest/ (source collection, parsing), finetune/ (LoRA)
├── models/          Ollama Modelfiles and model cards
├── eval/            evaluation questions (questions.toml)
├── scripts/         helper scripts (e.g. qwen-task.sh)
├── docs/rfc/        RFCs
└── .ai/             AI delegation tasks and logs (RFC-0005)
```

Pack categories are for now `crop` and `livestock`. The first pack is `packs/crop/tomato`.

### Crates

| Crate | Kind | Job | What it does not do |
|---|---|---|---|
| `yersu-types` | lib | Shared vocabulary: the `Tool` trait, `ToolSpec`, `ToolOutput`, `ToolError`, `Source`, `LicenseTier`. | No I/O, no logic. |
| `yersu-tools` | lib | Tools: climate (Open-Meteo), sun hours, product search (SearXNG), link verification. | Does not know the agent loop. |
| `yersu-bitig` | lib | Knowledge base (RAG): pack types, pack loading, search, the `knowledge_search` tool. | Does not call the model. |
| `yersu-tamga` | lib | Grow log: event types (`Event`), entry (`Entry`), storage (`Journal`). | Does not call the model or tools. |
| `yersu-core` | lib | Agent loop, tool registry (`ToolRegistry`), conversation state, model client trait, URL guard. | Does not implement tools, search or a UI. |
| `yersu-cli` | bin (`yersu`) | Terminal interface for development: `yersu chat`. | |
| `yersu-telegram` | bin | Telegram interface. | |
| `yersu-eval` | bin | Model comparison: question set, tool calling tests, metrics. | |

"Bitig" means "inscription, book" in Old Turkic; "tamga" means "stamp, mark".

### Dependency direction

An arrow means "depends on" (`A ──> B`: A uses B).

```
   yersu-cli     yersu-telegram     yersu-eval
        └──────────────┼──────────────┘
                       v
                  yersu-core ─────────────────┐
          ┌────────────┼────────────┐         │
          v            v            v         │
     yersu-tools  yersu-bitig  yersu-tamga    │
          │            │                      │
          └────────────┴──> yersu-types <─────┘
```

Rules:
- Dependencies flow only from bottom to top; there are no cycles.
- `yersu-tools`, `yersu-bitig` and `yersu-tamga` never depend on `yersu-core`.
- `yersu-tamga` does not depend on `yersu-types` for now either; it can be added if the need arises.

**Why does `yersu-types` exist?** If the `Tool` trait lived in core, `yersu-tools`, which implements tools, would have
to depend on core, breaking the "tools do not depend on core" rule. Putting the trait in tools would make
`yersu-bitig` (which offers the `knowledge_search` tool) depend on tools. A small, logic-free "leaf" crate solves
both problems. This decision was made with Kayra in Phase 0.5.

### Data flow

One chat turn (Phase 1+ goal):

1. The interface (`cli` or `telegram`) passes the user message to `Agent::handle`.
2. `yersu-core` appends the message to the state and sends the messages and tool definitions (`ToolSpec`) to the
   model client (`ModelClient`, Ollama).
3. The model either writes an answer or calls a tool. A tool call goes through `ToolRegistry` to the relevant
   `Tool::call`: climate, sun hours, product search, link verification or `knowledge_search` (bitig).
4. Every `ToolOutput` carries content and a list of sources (`Source`). Core adds the URLs in the sources to the
   `allowed_urls` set.
5. The model writes the final answer. **URL guard:** if the answer contains a URL outside `allowed_urls`, the answer
   is rejected or the URL is removed ([RFC-0004](0004-data-and-sources.md)).
6. If the user reports an event ("I watered today"), core writes it to the `yersu-tamga` log as an `Entry`.

Pack flow (offline):

```
source (URL/PDF) ─ ml/ingest ─> draft facts ─ human review ─> packs/*.yaml ─ schema validation (CI)
                                                                          │
                                                       yersu-bitig: load, embed, index (LanceDB)
```

### Schemas

- `schemas/pack.schema.json` ↔ `yersu_bitig::pack::Pack`
- `schemas/sources.schema.json` ↔ `yersu_types::source::{SourceList, Source}`
- `schemas/tamga.schema.json` ↔ `yersu_tamga::{Entry, Event}`

The schema and the Rust type change in the same commit. Rust tests check that the enum values in the schema match
the Rust enums exactly. Field names, enum values, pack directories and ids (`crop/tomato`) are in English;
names in other languages live in `names.common` and facts may set `lang`. Dates are kept as text for now (`YYYY-MM-DD`, RFC 3339); the choice of a date library is an open
question.

### Memory budget

The 16 GB of unified memory is shared between the following (numbers will be measured in Phase 1; an ordering is
given here):

1. The operating system and other applications: the biggest uncertainty.
2. The language model (4-bit quantized 9-12B): the largest item ([RFC-0003](0003-model-strategy.md)).
3. The embedding model: must be small; it must fit in memory at the same time as the language model.
4. The Yersu processes (Rust) and LanceDB: kept small; a new heavy dependency requires an RFC.

Rules: only one language model is loaded at a time; LoRA adapters do not copy the base model; the Python pipeline
(training, parsing) does not have to run at the same time as the agent.

## Alternatives

- **All Python:** Direct access to the ML ecosystem, but memory and deployment are harder for a long-running agent
  and Telegram bot. Python stays only in the offline pipeline.
- **A single crate:** Simple at the start, but the dependency direction cannot be enforced and boundaries become
  unclear for contributors.
- **The `Tool` trait in core plus adapters:** Prevents the cycle but requires repetitive wrapper code for every tool.
- **Keeping the trait in `yersu-tools`:** Fewer crates, but bitig offering a tool would introduce a dependency on
  tools.
- **A database for packs:** Version control, review and contributing via PR become harder. YAML + git was chosen.

## Open questions

- Should the `Tool` trait be async? (tokio + `async-trait` or boxed futures; `dyn Tool` compatibility.) Probably yes,
  since tools will make network calls; decision in Phase 1.
- YAML reader: `serde_yaml` is no longer maintained; alternatives will be evaluated.
- `jiff` or `chrono` for date types?
- The memory footprint of the embedding model and LanceDB's Rust client.
- Which tool will do schema validation in CI (Python `jsonschema` or Rust)?
- Will the Telegram bot and the CLI be the same process or separate processes?
