# ml/finetune/: LoRA training

Purpose: train a per-domain LoRA adapter on top of the chosen base model (like `yersu-balcony-12b`).

When: only if yersu-eval shows that RAG + tools are not enough, and only for tone, tool calling format or farming
terminology in the supported languages ([RFC-0003](../../docs/rfc/0003-model-strategy.md)). Not for adding knowledge.

The tool (MLX or something else) is an open question in RFC-0003. Status: empty.
