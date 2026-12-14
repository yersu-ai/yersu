---
name: write-rfc
description: Write or update an RFC under docs/rfc/ (English). Use for new crates, heavy dependencies, breaking schema changes, model decisions, or anything touching the product principles.
---

# Write an RFC

Process: `docs/rfc/0000-rfc-process.md`.

1. Check it needs an RFC (0000 "When an RFC is needed"). Check existing RFCs for overlap; prefer updating a Draft RFC.
2. Number: next free `NNNN` (`ls docs/rfc`). File: `docs/rfc/NNNN-short-name.md` (English, ASCII, hyphens).
3. Template, headings exactly:
   ```markdown
   # RFC NNNN: Title

   - Status: Draft
   - Author: Kayra
   - Date: YYYY-MM-DD

   ## Summary
   ## Motivation
   ## Design
   ## Alternatives
   ## Open questions
   ```
4. Style: plain English for a reader who is new to ML and farming; explain jargon once in parentheses.
   Turkish only for proper names (gloss them once). No em dash character. No invented numbers: write "to be measured" or `TODO:`.
5. Design: always state the memory impact (16 GB M2 Pro) and which schemas/crates change.
6. Link related RFCs: `[RFC-0002](0002-architecture.md)`. Keep RFC-0002's tree and crate table in sync with reality.
7. Only Kayra changes Status to Accepted/Rejected. Agents write Draft only.
8. Long drafts may be delegated to Qwen (`delegate-to-qwen`); final editing and consistency are yours.
