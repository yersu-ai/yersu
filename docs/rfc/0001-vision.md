# RFC 0001: Vision

- Status: Draft
- Author: Kayra
- Date: 2026-12-14

## Summary

Yersu is a farming assistant/agent that runs entirely locally with open-source models.
Its name comes from the "Yer-Sub" ("sacred earth and water") concept in the Orkhon inscriptions.
It answers the user in their own language, works for any country and climate, grounds every piece of information it gives in a source and
keeps the farmer's data on their device. Models run locally via Ollama; the target hardware is
an Apple M2 Pro with 16 GB of unified memory. The project is Apache-2.0 licensed;
it is developed on GitHub under yersu-ai/yersu and on Hugging Face under the yersu organization.
The first goal is to accompany a user who wants to grow tomatoes on a balcony from start to finish.

## Motivation

Farming knowledge today is scattered: in forums, brochures, videos and
experts' heads. Most of this knowledge is closed source or dependent on cloud
services. There is no farming assistant that speaks the farmer's language, works without
internet and shows the source of every recommendation. Yet the farmer's data
(their field, location, growing history) should stay with them, not in a cloud
service's database.

There is no revenue expectation from this project. The goal is two things: to
make production easier and to learn. One person is starting the project: Kayra,
a software engineer, new to LLMs, model training and farming. These RFCs serve
as both a roadmap and learning notes.

The community vision is the spirit of imece (the Anatolian tradition of
neighbours working together on one task): a one-person start today, a shared
knowledge pool tomorrow. Most contributions are expected to be knowledge packs
(`packs/`), not code. That is, a gardener's tomato calendar or a vet's goat care
notes add value to the project without writing code. The source and license
rules for packs are defined in [RFC-0004](0004-data-and-sources.md).

## Design

### Principles

1. Local: data stays on the device. The internet is used only for tools
   (for example product search and link verification). Model inference and the
   grow log are local.
2. Sourced: every piece of information rests on a source. Links, prices and
   numbers are never fabricated; a URL that is not in a tool result cannot
   enter the output. If there is no source, the agent says "I don't know" or
   asks the user.
3. Open: the code, knowledge packs and model weights are open. Anyone can
   inspect them, contribute and run them on their own device.
4. Health boundary: on health topics (medicine doses etc.) no exact numbers are
   given; the user is referred to an expert.
5. International: Yersu is not tied to one country. It answers in the user's
   language and uses tools that work for any location (e.g. Open-Meteo). Turkish
   is the first test language because the project starts there; packs use English
   ids and may contain facts in any language (see [RFC-0004](0004-data-and-sources.md)).

### First use scenario

The user says "I want to grow tomatoes". The agent, in order:

1. Collects the conditions: location, climate, aspect (the direction the
   balcony faces for sun), space. It asks the user about everything it does not
   know; it does not assume.
2. Derives the needs from these conditions: pot, soil, seed/seedling, watering,
   fertilizing and so on.
3. Produces a materials list and a planting-care calendar with real, verified
   product links. Links are found and verified with tools
   (see [RFC-0004](0004-data-and-sources.md)).
4. Manages the process: watering and fertilizing reminders, grow log.

Architecture details are in [RFC-0002](0002-architecture.md).

### Roadmap

Domain phases (in order):

1. Balcony farming, first target tomato.
2. Grow log and sensors.
3. Small livestock, especially goats.
4. Image processing with a camera.
5. Health triage and finding a vet (referral, not diagnosis).
6. Drones in the distant future.

Short-term technical phases:

- Phase 0: foundation and RFCs (including these documents).
- Phase 0.5: folder and crate skeletons, schemas (no logic; an empty structure that compiles).
- Phase 1: yersu-eval (a 30-question farming question set, Turkish first, and tool calling
  tests). Model selection is based on this evaluation
  (see [RFC-0003](0003-model-strategy.md)).

### Out of scope

- A commercial product or subscription.
- Dependence on cloud APIs.
- Definite medical or veterinary diagnosis.
- Advice without sources.
- Large-scale industrial farming (for now).

### Risks and mitigations

| Risk | Mitigation |
|---|---|
| Wrong farming advice causes harm | Every fact is tied to a source; referral to an expert on health topics; the fabrication rate is measured with eval. |
| Small local models hallucinate | Knowledge comes from RAG and tools, not from the model; yersu-eval measures the fabrication rate. |
| The 16 GB memory limit | Small models, quantization and a single model + LoRA strategy; memory usage is measured with eval. |
| One person's motivation/time limit | Small phases, a working product at every phase; sharing the load through imece. |
| Source licenses | License tiers and a review process ([RFC-0004](0004-data-and-sources.md)). |
| No community forming | Lower the contribution threshold: pack contributions, not code; a simple contribution guide ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

## Alternatives

- A cloud-based assistant wrapper: stronger models, but data leaves the device,
  internet becomes mandatory, and cost and dependence arise.
  It conflicts with the local and privacy principles.
- Just an information site/wiki: it would lack the agent's abilities to
  personalize to conditions, remind and manage the process.
- Adapting a general-purpose assistant to farming: without local farming
  terminology, source discipline and domain packs, the principles cannot be
  guaranteed.

## Open questions

- In which order are languages added after Turkish and English? Who reviews packs
  written in a language the maintainers do not speak?

- What will the community communication channel be? TODO: to be decided.
- Who will run the pack review process? Will it start with one person and be
  handed over to the community?
- How will pack acceptance criteria be made concrete so the principles are not
  compromised?
- What thresholds (user count, eval success) will be required to move into the
  sensor and camera phases?
