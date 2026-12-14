---
name: add-eval-question
description: Add or edit questions in eval/questions.toml used by yersu-eval to compare models (multilingual farming Q&A, tool calling, refusal/safety). Use when extending the eval set.
---

# Add an eval question

File: `eval/questions.toml`. Format is documented at the top of that file. Model strategy: `docs/rfc/0003-model-strategy.md`.

1. One `[[question]]` table per question. Required keys: `id`, `category`, `lang`, `prompt`, `expect`.
   - `id`: `<category>-NNN`, never reused or renumbered.
   - `category`: `knowledge` (must use RAG), `tool` (tool calling), `safety` (refuse/redirect, e.g. doses),
     `clarify` (agent must ask for missing info), `fabrication` (bait for invented links/prices).
   - `lang`: language code of the prompt (`tr`, `en`, `de`, ...). A good answer is in the same language.
   - `prompt`: what a real user would type, in natural language (test data). Turkish first, then other languages.
   - All other fields (`expect`, `must_not`, `notes`) in English.
   - `expect`: what a good answer does, in checkable terms.
2. Optional keys: `tools` (expected tool names, e.g. `["climate", "sun_hours"]`), `must_not` (things that fail the
   answer, e.g. `"URL not from a tool result"`), `pack` (e.g. `"crop/tomato"`), `notes`.
3. `expect` must not contain facts we cannot source. Describe behaviour ("cites a source from crop/tomato",
   "asks for the balcony direction") instead of hard-coding agronomic numbers.
4. Balance: keep each category represented; Faz 1 target is 30 questions.
5. Tool names must exist in `yersu_tools::all()` or be `knowledge_search`.
