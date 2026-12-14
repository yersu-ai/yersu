# schemas/: data contracts

JSON Schema (2020-12) files read by both Rust and Python. This is the "single source of truth" for a data format.

| Schema | What it defines | Rust counterpart |
|---|---|---|
| `pack.schema.json` | Knowledge pack (`packs/*/*/pack.yaml`) | `yersu_bitig::pack::Pack` |
| `sources.schema.json` | Source list (`packs/*/*/sources.yaml`) | `yersu_types::source::SourceList` |
| `tamga.schema.json` | Grow-log entry (on the user's device) | `yersu_tamga::Entry` |

## Rules

- A schema and its Rust type change **in the same commit**. Rust tests check that enum values match the schema.
- Field names and enum values are English, `snake_case`. Descriptions (`description`) are English.
- Backward-incompatible change: `schema_version` increases and an RFC is required ([RFC-0000](../docs/rfc/0000-rfc-process.md)).
- `$id` addresses point to the raw file on GitHub; editors provide autocompletion for YAML files via the
  `# yaml-language-server: $schema=...` line.

## Who contributes

Schema changes are architectural decisions; open an issue or an RFC first. Validation:
`uvx --from check-jsonschema check-jsonschema --check-metaschema schemas/*.json`.
