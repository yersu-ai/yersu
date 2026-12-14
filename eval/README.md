# eval/: eval questions

`questions.toml` is the multilingual question set (Turkish first; every question has a `lang`) used to compare
candidate models. `crates/yersu-eval` reads this file,
asks each question to the models in Ollama through yersu-core, and writes the results under `results/`
(`results/` is not committed to git).

What is measured ([RFC-0003](../docs/rfc/0003-model-strategy.md)): answer quality, tool calling accuracy, source
citation, hallucination rate, latency, memory.

Who contributes: everyone. Questions real users would ask are the most valuable. The rules are at the top of
`questions.toml` and in `.claude/skills/add-eval-question/SKILL.md`. In short: describe the behaviour ("cites
sources", "asks about orientation"); do not write farming numbers without a source.
