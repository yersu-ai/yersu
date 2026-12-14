# packs/: knowledge packs

Yersu's farming knowledge comes from here. A **knowledge pack** is a folder of short, sourced facts about a single
plant or animal. The agent finds these facts via RAG and shows their sources in its answer.
This is the easiest and most valuable way to contribute to the project: you do not need to know code, a text editor
is enough.

## Structure

```
packs/
└── <category>/            ekin (crops) or hayvan (animals)
    └── <id>/              Turkish, lowercase, ASCII, hyphenated: domates (tomato), keci (goat), cilek
        ├── pack.yaml      facts      (schema: schemas/pack.schema.json)
        └── sources.yaml   sources    (schema: schemas/sources.schema.json)
```

Example skeleton: [`ekin/domates/`](ekin/domates/).

## How to write a fact

```yaml
facts:
  - id: saksi-hacmi           # unique within the pack
    topic: saksi              # short topic slug: isik (light), sulama (watering), toprak (soil), saksi (pot), hasat (harvest)...
    statement: "..."          # ONE claim, in your own words
    sources: [source-id]      # at least one source from sources.yaml
    sensitive: false          # true for health/medicine topics
```

- One fact, one claim. Write short, separate facts instead of long paragraphs; RAG finds them better.
- If you give a number, make sure it appears exactly like that in the source. Do not guess.
- Mark health and medicine topics with `sensitive: true`. For these facts the agent gives no exact doses and refers
  to an expert.
- Do not write what you are not sure about. Leaving a gap is better than a confident error.

## Source rules

Every source has a **license tier** ([RFC-0004](../docs/rfc/0004-data-and-sources.md)):

| Tier | Example | What you may do |
|---|---|---|
| `open` | CC-BY, CC0, public domain | Summarize, cite. The `license` field is required. |
| `free_copyrighted` | Institutional brochure, blog | Short facts in your own words only. Do not copy text. |
| `paywalled` | Paid journal, book | Bibliographic details and a one-sentence summary of your own in `notes` only. |

- `url` must be an address you actually opened and checked. Do not add a link suggested by AI without opening it.
- Write the `accessed` date in quotes: `"2026-12-14"`.
- Personal data (location, name, photo) does not go into a pack.

## Statuses

`draft` (being written) → `review` (awaiting review) → `approved` (the agent uses it). New packs start as `draft`;
only the reviewer advances the status.

## Validation

```sh
uvx --from check-jsonschema check-jsonschema --schemafile schemas/pack.schema.json packs/ekin/domates/pack.yaml
uvx --from check-jsonschema check-jsonschema --schemafile schemas/sources.schema.json packs/ekin/domates/sources.yaml
```

Detailed contribution process: [CONTRIBUTING.md](../CONTRIBUTING.md).
