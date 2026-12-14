# ml/ingest/: source collection and parsing

Purpose: produce **draft** facts and a `sources.yaml` entry for `packs/` from a source (web page, PDF).

Rules ([RFC-0004](../../docs/rfc/0004-data-and-sources.md)):
- Content of sources with license tier `paywalled` is not processed.
- Text is not copied from `free_copyrighted` sources; the output is rewritten by a human in their own words.
- Output is always a draft; it does not enter a pack without human review.

Status: empty. After phase 1.
