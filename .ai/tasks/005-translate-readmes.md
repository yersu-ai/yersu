# 005: Translate READMEs and CONTRIBUTING to English

## Goal
The project switched its documentation language to English. Translate the files below from Turkish to clear,
plain English for an international open-source audience. Faithful translation, not a rewrite: keep every rule,
table row, command, link and TODO. Do not add new content or claims.

## Read
- AGENTS.md, QWEN.md

## May touch (edit in place)
- CONTRIBUTING.md
- crates/README.md
- packs/README.md
- schemas/README.md
- models/README.md
- scripts/README.md
- eval/README.md
- ml/README.md, ml/ingest/README.md, ml/finetune/README.md

## Rules
- Title style: `# <dir>/: <English description>`, e.g. `# packs/: knowledge packs`.
- Each README keeps a short "Who contributes" part (translate "Kim katkı verir").
- CONTRIBUTING.md: title becomes `# Contributing to Yersu`; drop the Turkish/English bilingual phrasing
  (the document is English only now). The RFC short name in the RFC section becomes `docs/rfc/NNNN-short-name.md`,
  RFC status `Draft`.
- Keep these Turkish proper names as they are, glossed once where useful: Yersu, bitig (Old Turkic "inscription,
  book"), tamga ("stamp, mark"), imece (Anatolian tradition of neighbours working together on one task).
  Pack directory names and ids stay Turkish: `ekin` (crops), `hayvan` (animals), `domates` (tomato), `keci` (goat).
- In packs/README.md the topic examples `isik, sulama, toprak, saksi, hasat` stay as they are (they are slugs);
  you may gloss them: light, watering, soil, pot, harvest.
- Keep all code blocks, YAML examples, paths, identifiers and links unchanged; translate only comments inside
  code blocks.
- Turkish technical terms explained in parentheses become the English term.
- Do not use the em dash character. Keep line width around 120 characters; end every file with a newline.

## Acceptance criteria
- No Turkish prose left, except proper names, pack ids/slugs listed above.
- Same tables, rows, commands and links as before.
- `grep -c '—'` is 0 for every touched file.

## Forbidden
- Touching files outside "May touch", git commands, adding facts, numbers, links or sources.
