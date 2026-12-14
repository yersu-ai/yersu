# ml/: veri ve model boru hattı (Python)

Rust çekirdeğinin dışında kalan, çevrimdışı çalışan Python işleri. [uv](https://docs.astral.sh/uv/) ile yönetilir.

| Modül | Ne için | Durum |
|---|---|---|
| `ingest/` | Kaynakları toplar ve ayrıştırır, insan incelemesi için taslak olgu üretir. Paketlere doğrudan yazmaz. | Boş |
| `finetune/` | `yersu-<alan>-<boyut>` ailesi için LoRA eğitimi. Yol haritasının son adımı. | Boş |

```sh
cd ml
uv sync                      # .venv'i kurar (Python 3.12, .python-version ile sabit)
uv run python -m ingest      # modül eklendikten sonra
```

- Python 3.12'ye sabitlendi, çünkü ML kütüphanelerinin (MLX, PyTorch) en geniş desteklediği sürüm bu.
- Ağır bağımlılık (torch, mlx, transformers) eklemeden önce bellek etkisini düşün ([RFC-0002](../docs/rfc/0002-mimari.md)).
  Eğitim ve ayrıştırma, ajanla aynı anda çalışmak zorunda değil.
- `uv.lock` commit edilir; CI `uv sync --locked` çalıştırır.

Kim katkı verir: veri ve ML ile ilgilenenler. Her modülün kendi README'si var.
