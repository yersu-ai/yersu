# RFC 0004: Data and Sources

- Status: Draft
- Author: Kayra
- Date: 2026-12-14

## Summary

Yersu's knowledge comes from knowledge packs (`packs/`) and tools; every fact
is tied to at least one source. This RFC defines the license tiers for
sources, the record schema, citation rules, verification of product links and
protection of personal data. The basic rule: links, prices and numbers are
never fabricated; a URL that is not in a tool result cannot enter the output.

## Motivation

When farming advice is wrong it can cause real harm (wrong watering, wrong
fertilizer, wrong pesticide). That is why every piece of the agent's knowledge
must have an auditable source. The second problem is legal and ethical: some
sources are openly licensed, some are free but copyrighted, some are behind a
paywall. Copying them all the same way would be a license violation. A tiered
license policy makes it possible both to grow the knowledge base and to
respect the rights of sources. The third problem is trust: the user must know
that the product link given is real and the price is current.

## Design

### Source license tiers

Every source is assigned to one of three tiers (the schema values are in
parentheses):

1. Openly licensed (`open`): CC-BY, CC-BY-SA, CC0, public domain and openly
   licensed official publications. The text may be processed and summarized
   into a pack; the attribution required by the license is given. The effect
   of "share under the same license" conditions such as CC-BY-SA on the pack
   license is an open question.
2. Free but copyrighted (`free_copyrighted`): sources that are freely
   accessible but have no open license (e.g. institutional brochures, blogs).
   The text is not copied; short facts are written in our own words and the
   source is cited.
3. Paywalled (`paywalled`): sources behind a paywall. Only the bibliographic
   record (title, author, publisher, year) and a short summary in our own
   words are kept; content is not copied and no full text enters the
   model/RAG.

### Source records and schema

Every fact is tied to at least one source. Sources are kept within the pack in
the `packs/<category>/<id>/sources.yaml` file; the schema is in
`schemas/sources.schema.json` and is kept in sync with the Rust types. Record
fields:

| Field | Description |
|---|---|
| `id` | Source id (unique within the pack). |
| `title` | Title of the source. |
| `url` | Address, if any. |
| `license_tier` | `open`, `free_copyrighted` or `paywalled`. |
| `license` | SPDX-like license name, if any (e.g. CC-BY-4.0). |
| `publisher` | Publisher. |
| `authors` | Authors, if any. |
| `year` | Publication year, if any. |
| `accessed` | Access date, YYYY-MM-DD. |
| `notes` | Free-form notes. |

### Citation rules

- The agent shows the sources of the facts it uses in its answer.
- If there is no source, it says "I don't know" or asks the user; it does not
  fill the gap with a guess.
- On health topics (medicine doses etc.) no exact numbers are given; the user
  is referred to an expert ([RFC-0001](0001-vision.md)). In packs, such facts
  are marked with `sensitive: true` (`schemas/pack.schema.json`); the agent
  does not give the numbers in these facts to the user as exact values.
- For sources in the `open` tier the `license` field is mandatory; the schema
  checks this.

### Link verification

Product links come from tools, not from the model:

1. The product is found with a SearXNG search.
2. The link verification tool checks over HTTP that the page is reachable and
   that the page content matches the product.
3. A URL that is not in a tool result cannot enter the output.
4. A price is given only from a tool result and together with its date
   (like "price seen on ..."); no price estimation is done.

For the place of tools in the architecture, see
[RFC-0002](0002-architecture.md).

### Personal data

- The grow log and location information stay on the device; they are not sent
  out.
- No personal data enters knowledge packs: packs contain general, shareable
  information; the user's location, log or photos cannot be subject to pack
  review and publication.

### Languages

- Pack directories, ids, topics and all schema keys are English (`packs/crop/tomato`).
- Common names live in `names.common`, keyed by language code; English is required (`en: Tomato, tr: Domates`).
- Facts are written in English by default. A contributor may write in their own language and set `lang`
  (`lang: tr`). Retrieval uses a multilingual embedding model, so a question in one language can find a fact
  written in another; the agent answers in the user's language.
- Sources may be in any language.

## Alternatives

- Using only openly licensed sources: legally the cleanest path, but a
  significant part of farming knowledge in many languages is not openly licensed; the
  knowledge base would stay narrow. Tiers 2 and 3 close this gap with
  citation, without copying.
- Crawling the web live (no packs, a search for every question): knowledge
  stays fresh but source quality cannot be controlled, offline operation
  breaks and the fabrication risk grows. Packs provide a curated core; live
  search is used only for tool jobs such as product links.
- Not showing sources: smoother answers but auditability and trust end;
  it is against the project's sourced knowledge principle.

## Open questions

- Who will decide the license tier? How will the pack reviewer role be
  defined; will it start with one person?
- How will broken links be checked periodically (frequency, tool, what happens
  to facts with broken links)? TODO: to be decided.
- What is the license status of official farming publications in each country (starting with Turkey)?
  TODO: to be researched per publisher; no assumptions will be made.
- Many facts depend on climate (e.g. sowing dates). How are facts scoped to a region: Köppen climate zones,
  hardiness zones, countries? TODO: decide after Phase 1; until then such facts name their region in the
  statement.
- Can sources in one language back a fact written in another? (Assumed yes, if the reviewer can read both.)
- How do summaries derived from CC-BY-SA sources affect the pack license?
  Will packs be published under a separate license or under the same license
  as the source?
