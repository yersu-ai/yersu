---
name: add-knowledge-pack
description: Add or extend a sourced knowledge pack under packs/<category>/<id>/ (pack.yaml + sources.yaml). Use when adding crop/animal knowledge or reviewing a pack contribution.
---

# Add a knowledge pack

Rules: `packs/README.md`, licensing: `docs/rfc/0004-data-and-sources.md`.
Schemas: `schemas/pack.schema.json`, `schemas/sources.schema.json`. Example: `packs/crop/tomato/`.

1. Location: `packs/<category>/<id>/` with `category` in `crop | livestock`, `id` English lowercase ASCII with
   hyphens (`tomato`, `goat`). Names in other languages go in `names.common` (`en` required). `pack.yaml` `id` and `category` must match the path.
2. Sources first. Each entry in `sources.yaml` needs `id`, `title`, `license_tier`, `accessed` ("YYYY-MM-DD", quoted);
   `license` is required for `open`. Pick the tier honestly:
   - `open`: may summarise with attribution.
   - `free_copyrighted`: short facts in our own words only, no copied text.
   - `paywalled`: bibliographic record + own one-line summary in `notes`; no content.
   Never invent a source or URL. A URL must be one a human (or a tool run) actually opened.
3. Facts: one claim each, own words, `sources` with at least one id from `sources.yaml`.
   Health/medicine facts: `sensitive: true`, no exact doses.
4. Status: new packs start as `draft`. Only a human reviewer moves them to `review`/`approved`.
5. Validate: until a CI validator exists, check against the schemas with
   `uvx --from check-jsonschema check-jsonschema --schemafile schemas/pack.schema.json packs/<category>/<id>/pack.yaml`
   (same for `sources.yaml` with `sources.schema.json`).
6. Unknown? Write `TODO:` and leave it out of `facts`. An honest gap beats a confident guess.
