# 004: Translate RFCs 0000-0004 and docs index to English

## Goal
The project switched its documentation language to English. Translate the files below from Turkish to clear,
plain English for an international open-source audience. This is a faithful translation, not a rewrite:
keep every rule, list item, table row, link, TODO and open question. Do not add new content or claims.

## Read
- AGENTS.md, QWEN.md

## May touch (edit in place)
- docs/rfc/0000-rfc-process.md
- docs/rfc/0001-vision.md
- docs/rfc/0002-architecture.md
- docs/rfc/0003-model-strategy.md
- docs/rfc/0004-data-and-sources.md
- docs/README.md

Do NOT touch docs/rfc/0005-ai-assisted-development.md.

## Rules
- RFC header and headings become exactly:
  ```
  # RFC NNNN: Title

  - Status: Draft
  - Author: Kayra
  - Date: 2026-12-14

  ## Summary
  ## Motivation
  ## Design
  ## Alternatives
  ## Open questions
  ```
  Status values in 0000: Draft, Accepted, Implemented, Rejected, Superseded by NNNN.
- In RFC-0000, file naming becomes `docs/rfc/NNNN-short-name.md` with an **English**, ASCII, hyphenated short name;
  the RFC language is **English**. Keep: code/type/field names in English.
- Keep these Turkish proper names as they are, with a short gloss the first time they appear in a document:
  Yersu, Yer-Sub ("sacred earth and water", Orkhon inscriptions), bitig (Old Turkic "inscription, book"),
  tamga ("stamp, mark"), imece (Anatolian tradition of neighbours working together on one task).
  Pack directory names and ids stay Turkish: `ekin` (crops), `hayvan` (animals), `domates` (tomato), `keci` (goat).
- Keep all code blocks, diagrams, paths, identifiers and links unchanged (link targets are already correct).
  Inside the ASCII diagrams in 0002, translate only Turkish words.
- Turkish terms explained in parentheses in the original (e.g. "nicemleme (quantization)") become the English term.
- Keep the plain, teaching tone: explain jargon once.
- Do not use the em dash character. Use commas, colons or parentheses.
- Keep line width around 120 characters; end every file with a newline.

## Acceptance criteria
- No Turkish prose left, except the proper names and pack ids listed above and quoted Turkish user input.
- Same number of sections, list items and table rows as before.
- `grep -c '—'` is 0 for every touched file.

## Forbidden
- Touching files outside "May touch", git commands, adding facts, numbers, links or sources.
