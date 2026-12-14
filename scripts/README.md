# scripts/: yardımcı betikler

| Betik | Ne yapar |
|---|---|
| `qwen-task.sh` | `.ai/tasks/NNN-*.md` görev dosyasını Qwen Code'a (headless) verir, çıktıyı `.ai/runs/NNN.log`'a ekler, Qwen'in çıkış kodunu korur. |

```sh
scripts/qwen-task.sh .ai/tasks/001-ornek.md
QWEN_MODEL=... scripts/qwen-task.sh .ai/tasks/001-ornek.md    # isteğe bağlı model seçimi
```

Varsayılan onay modu `auto-edit`: Qwen dosya düzenleyebilir ama shell komutu çalıştıramaz. Protokol:
[RFC-0005](../docs/rfc/0005-ai-destekli-gelistirme.md).

Kim katkı verir: herkes. Betikler `bash`, `set -euo pipefail` ile, başında kullanım açıklamasıyla yazılır.
