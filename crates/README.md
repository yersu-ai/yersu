# crates/: Rust workspace

Yersu'nun çekirdeği. Ayrıntılı mimari: [RFC-0002](../docs/rfc/0002-mimari.md). Kurallar: `.claude/skills/rust-conventions/SKILL.md`.

| Crate | Tür | Tek cümle |
|---|---|---|
| `yersu-types` | lib | Herkesin paylaştığı sözlük: `Tool` trait'i, kaynak (`Source`) ve hata tipleri. |
| `yersu-tools` | lib | Ajanın araçları: iklim, güneş saati, ürün arama, link doğrulama. |
| `yersu-bitig` | lib | Bilgi tabanı: paketleri yükler, arar, `knowledge_search` aracını sunar. |
| `yersu-tamga` | lib | Yetiştirme günlüğü: olay tipleri ve kayıtlar. |
| `yersu-core` | lib | Ajan döngüsü: araç kaydı, konuşma durumu, model istemcisi, URL koruması. |
| `yersu-cli` | bin `yersu` | Geliştirici için terminal arayüzü (`yersu chat`). |
| `yersu-telegram` | bin | Telegram arayüzü. |
| `yersu-eval` | bin | Modelleri `eval/questions.toml` ile karşılaştırır. |

Bağımlılık yönü tek taraflıdır: `types` ← `tools`, `bitig`, `tamga` ← `core` ← `cli`, `telegram`, `eval`.
`tools`, `bitig`, `tamga` asla `core`'a bağımlı olmaz.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Kim katkı verir: Rust geliştiricileri. Yeni crate veya ağır bağımlılık için önce RFC.
