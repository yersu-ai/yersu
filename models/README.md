# models/: model tarifleri ve kartları

Ollama Modelfile'ları ve model kartları burada olacak. Model ağırlıkları (`.gguf`, `.safetensors`) repoya
**girmez**; Hugging Face'te `yersu/` altında yayınlanır.

Planlanan yapı ([RFC-0003](../docs/rfc/0003-model-stratejisi.md)):

```
models/
└── yersu-balkon-12b/
    ├── Modelfile      taban model + LoRA adaptörü + sistem promptu (Ollama tarifi)
    └── README.md      model kartı: taban model ve lisansı, eğitim verisi, eval sonuçları, sınırlar
```

İsimlendirme: `yersu-<alan>-<boyut>`. Taban model seçimi yersu-eval sonuçlarıyla yapılacak; şimdilik boş.

Kim katkı verir: model eğitimi yapanlar. Her model kartı eval sonuçlarını ve bellek kullanımını içermelidir.
