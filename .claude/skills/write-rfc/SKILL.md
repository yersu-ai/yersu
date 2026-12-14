---
name: write-rfc
description: Write or update an RFC under docs/rfc/ (Turkish). Use for new crates, heavy dependencies, breaking schema changes, model decisions, or anything touching the product principles.
---

# Write an RFC

Process: `docs/rfc/0000-rfc-sureci.md`.

1. Check it needs an RFC (0000 "Ne zaman RFC gerekir"). Check existing RFCs for overlap; prefer updating a Taslak RFC.
2. Number: next free `NNNN` (`ls docs/rfc`). File: `docs/rfc/NNNN-kisa-ad.md` (Turkish, ASCII, hyphens).
3. Template, headings exactly:
   ```markdown
   # RFC NNNN: Başlık

   - Durum: Taslak
   - Yazar: Kayra
   - Tarih: YYYY-MM-DD

   ## Özet
   ## Motivasyon
   ## Tasarım
   ## Alternatifler
   ## Açık sorular
   ```
4. Style: plain Turkish for a reader who is new to ML and farming; explain jargon once in parentheses.
   Code/type/field names in English. No em dash character. No invented numbers: write "ölçülecek" or `TODO:`.
5. Tasarım: always state the memory impact (16 GB M2 Pro) and which schemas/crates change.
6. Link related RFCs: `[RFC-0002](0002-mimari.md)`. Keep RFC-0002's tree and crate table in sync with reality.
7. Only Kayra changes Durum to Kabul/Reddedildi. Agents write Taslak only.
8. Long drafts may be delegated to Qwen (`delegate-to-qwen`); final editing and consistency are yours.
