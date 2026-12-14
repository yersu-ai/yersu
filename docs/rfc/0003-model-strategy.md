# RFC 0003: Model Strategy

- Status: Draft
- Author: Kayra
- Date: 2026-12-14

## Summary

Yersu uses a model family consisting of a single base model and LoRA adapters
trained per task/domain. LoRA is a small "add-on" attached alongside the base
model without changing its weights; this way there is no need to train and
store a separate full model per domain. Models run locally via Ollama and are
published on Hugging Face under the `yersu/` organization. The base model is
chosen with yersu-eval measurements, not assumptions. Fine-tuning is the last
step: RAG and tools are set up first.

## Motivation

The target hardware is an Apple M2 Pro with 16 GB of unified memory. This
memory is shared between the operating system, the application, the embedding
model and the language model; model selection is therefore a memory budget
problem. As domains multiply (balcony farming, goats, image processing),
keeping a separate full model per domain grows in disk, memory and maintenance
cost. A single base model + LoRA family keeps this cost small.

Also, because of the project's sourced knowledge principle, knowledge should
not be embedded in the model's weights: knowledge comes from packs (RAG) and
tools, with its source (see [RFC-0004](0004-data-and-sources.md)). The model's
job is to use this knowledge correctly, call tools and explain plainly in
the user's language.

## Design

### A single base model and a LoRA family

- One base model is chosen; LoRA adapters are trained per domain/task.
- Naming: `yersu-<domain>-<size>`. Examples: `yersu-balcony-12b`,
  `yersu-goat-12b`.
- Publication: under the `yersu/` organization on Hugging Face.
- Model cards and Ollama Modelfiles are kept in the repo under `models/`;
  every published model's card and run recipe become traceable in the repo.

### Candidate base models

There are two candidates. The properties below are expectations, not measured
results; the final choice will be made with yersu-eval results.

- Gemma 4 12B: expected to be strong in multilingual (including Turkish) and multimodal (image etc.)
  input. Could be an advantage for the later camera phase.
- Qwen3.5-9B: expected to be fast and strong at tool calling.
  Could be an advantage for the agent loop.

TODO: the candidates' licenses and current versions will be verified; the
effect of base model licenses on derived models is in the open questions.

### Evaluation-driven selection (yersu-eval)

yersu-eval measures:

- Answer quality on farming questions in several languages (a 30-question set, Phase 1; Turkish first,
  every question tagged with its language).
- Tool calling accuracy: is the right tool called with the right parameters?
- Source citation: do answers rest on pack sources?
- Fabrication rate: does it produce links, prices or numbers without sources?
- Latency: answer time.
- Memory usage: does it fit in the 16 GB budget?

Candidate models are compared on the same question set and the same tools; the
winner becomes the base model. The weights of the metrics (e.g. whether
fabrication rate or latency matters more) are an open question.

### Ordering: RAG and tools first, fine-tuning last

Fine-tuning is a weak and expensive way to add knowledge; memorized knowledge
goes stale and its source cannot be shown. That is why knowledge comes from
RAG, with sources. Fine-tuning is done only for the following purposes, and
only if eval shows it is needed:

- Style: plain language in the user's language, an explanation a non-technical reader can understand.
- Tool use format: consistency of tool calling calls.
- Farming terminology in the supported languages.

So the order: RAG + tools are set up, eval is run, and if the gap is only in
these three areas, LoRA training comes onto the agenda.

### Memory budget

The following must fit together in 16 GB of unified memory: the operating
system, the Yersu application, the embedding model and a 4-bit quantized
9-12B class language model. Quantization stores model weights with fewer bits,
lowering the memory requirement. No exact GB figure is given in this RFC; real
usage is determined by yersu-eval's memory measurement, and budget overruns
feed back into the model/quantization choice.

## Alternatives

- One large model (no domain separation): easy to maintain but hard to fit in
  the 16 GB budget; cannot be adapted per domain.
- Cloud API: strong models but data leaves the device and internet becomes
  mandatory; against the locality principle ([RFC-0001](0001-vision.md)).
- A separate full model per domain: high training and storage cost per domain;
  the LoRA family does the same job with much smaller files.
- Prompt engineering only (no fine-tuning): the cheapest path, and in the
  first stage this is what is actually done, so it is not rejected but the
  starting point. If eval shows a gap in style or tool format, LoRA is added
  on top.

## Open questions

- Which embedding model? How will its multilingual (cross-language) performance and memory footprint
  be measured? TODO: a candidate list will be prepared.
- What quantization level (is the 4-bit assumption enough, or is higher
  precision needed)?
- Will LoRA training be done with MLX or another tool?
- How do base model licenses (the Gemma license etc.) affect the publication
  and naming of derived models? TODO: the license texts will be examined.
- What will the weights of the eval metrics be?
