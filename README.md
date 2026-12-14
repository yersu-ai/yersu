# Yersu

**A fully local, open-source farming assistant that cites its sources.**

Yersu is an AI agent for small-scale growers that runs entirely on your own machine with open models (via
[Ollama](https://ollama.com)). Its knowledge comes from community-written, sourced knowledge packs, not from the
model's memory, and it never invents links, prices or numbers. Your data stays on your device.

The name comes from *Yer-Sub* ("sacred earth and water") in the Orkhon inscriptions.

> **Status: Phase 0.5, skeleton.** Nothing works end to end yet. The structure, schemas and design documents are in
> place; the evaluation harness (Phase 1) is next.

## Principles

- **Local:** models and your grow log run on your device. The network is used only by tools (weather, product search).
- **Sourced:** every fact links to a source. A URL that did not come from a tool result never reaches the output.
  Health questions (e.g. medicine doses) get no exact numbers, only a referral to an expert.
- **Open:** code, knowledge packs and model weights are open (Apache-2.0).

## Roadmap

Balcony growing (first target: tomatoes) → grow log and sensors → small livestock (goats) → camera-based
image understanding → health triage and finding a vet → drones, someday.

## Repository layout

| Path | Contents |
|---|---|
| `crates/` | Rust workspace: agent core, tools, knowledge base (bitig), grow log (tamga), CLI, Telegram, eval |
| `packs/` | Sourced knowledge packs (YAML). **The easiest way to contribute.** |
| `schemas/` | JSON Schemas shared by Rust and Python |
| `ml/` | Python pipeline (uv): source ingestion, LoRA fine-tuning |
| `models/` | Ollama Modelfiles and model cards |
| `eval/` | Evaluation questions for comparing models |
| `docs/rfc/` | Design documents (Turkish) |

## Getting started (developers)

```sh
cargo build --workspace
cargo run -p yersu-cli -- chat      # placeholder for now
cargo test --workspace
(cd ml && uv sync)
```

Requirements: stable Rust (1.85+), [uv](https://docs.astral.sh/uv/), Ollama. Target hardware: Apple Silicon with 16 GB.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). You do not need to write code: a well-sourced knowledge pack is the most
valuable contribution. Design decisions go through [RFCs](docs/rfc/0000-rfc-sureci.md).

## License

[Apache-2.0](LICENSE).

---

## Türkçe özet

**Yersu**, tamamen senin cihazında, açık kaynak modellerle (Ollama) çalışan ve kaynak gösteren bir tarım asistanıdır.
Bilgisini modelin hafızasından değil, toplulukla birlikte yazılan kaynaklı bilgi paketlerinden alır. Link, fiyat ve
rakam uydurmaz; sağlık konularında kesin doz vermez, uzmana yönlendirir. Verin sende kalır.

Adı, Orhun yazıtlarındaki "Yer-Sub" (kutsal toprak ve su) kavramından gelir.

İlk hedef balkonda domates. Ardından yetiştirme günlüğü ve sensörler, keçi başta olmak üzere küçükbaş hayvancılık,
kamera ile görüntü işleme, sağlık triyajı ve veteriner bulma geliyor.

Proje şu an **Faz 0.5 (iskelet)** aşamasında. Katkı vermek için kod bilmen gerekmez: kaynaklı bir bilgi paketi
(`packs/`) en değerli katkıdır. Ayrıntılar: [CONTRIBUTING.md](CONTRIBUTING.md), tasarım belgeleri:
[docs/rfc/](docs/README.md).
