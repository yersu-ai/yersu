# schemas/: veri sözleşmeleri

Rust ve Python'un ortak okuduğu JSON Schema (2020-12) dosyaları. Bir veri formatının "tek doğru tanımı" burasıdır.

| Şema | Ne tanımlar | Rust karşılığı |
|---|---|---|
| `pack.schema.json` | Bilgi paketi (`packs/*/*/pack.yaml`) | `yersu_bitig::pack::Pack` |
| `sources.schema.json` | Kaynak listesi (`packs/*/*/sources.yaml`) | `yersu_types::source::SourceList` |
| `tamga.schema.json` | Yetiştirme günlüğü kaydı (kullanıcının cihazında) | `yersu_tamga::Entry` |

## Kurallar

- Şema ve Rust tipi **aynı commit'te** değişir. Rust testleri enum değerlerinin şemayla eşleştiğini denetler.
- Alan adları ve enum değerleri İngilizce, `snake_case`. Açıklamalar (`description`) İngilizce.
- Geriye uyumsuz değişiklik: `schema_version` artar ve bir RFC gerekir ([RFC-0000](../docs/rfc/0000-rfc-sureci.md)).
- `$id` adresleri GitHub'daki ham dosyayı gösterir; editörler YAML dosyalarındaki
  `# yaml-language-server: $schema=...` satırıyla otomatik tamamlama yapar.

## Kim katkı verir

Şema değişiklikleri mimari karardır; önce bir issue veya RFC açın. Doğrulama:
`uvx --from check-jsonschema check-jsonschema --check-metaschema schemas/*.json`.
