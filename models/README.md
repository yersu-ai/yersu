# models/: model recipes and cards

Ollama Modelfiles and model cards will live here. Model weights (`.gguf`, `.safetensors`) do **not** go into the
repo; they are published on Hugging Face under `yersu/`.

Planned structure ([RFC-0003](../docs/rfc/0003-model-strategy.md)):

```
models/
└── yersu-balcony-12b/
    ├── Modelfile      base model + LoRA adapter + system prompt (Ollama recipe)
    └── README.md      model card: base model and its license, training data, eval results, limitations
```

Naming: `yersu-<domain>-<size>`. Base model selection will be made with yersu-eval results; empty for now.

Who contributes: people who train models. Every model card must include eval results and memory usage.
