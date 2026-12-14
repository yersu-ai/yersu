# packs/: bilgi paketleri

Yersu'nun tarım bilgisi buradan gelir. Bir **bilgi paketi**, tek bir bitki veya hayvan hakkında kısa, kaynaklı
olgulardan oluşan bir klasördür. Ajan bu olguları RAG ile bulur ve cevabında kaynaklarını gösterir.
Projeye en kolay ve en değerli katkı yolu budur: kod bilmen gerekmez, metin editörü yeter.

## Yapı

```
packs/
└── <kategori>/            ekin (bitkiler) veya hayvan
    └── <id>/              Türkçe, küçük harf, ASCII, tireli: domates, keci, cilek
        ├── pack.yaml      olgular       (şema: schemas/pack.schema.json)
        └── sources.yaml   kaynaklar     (şema: schemas/sources.schema.json)
```

Örnek iskelet: [`ekin/domates/`](ekin/domates/).

## Olgu nasıl yazılır

```yaml
facts:
  - id: saksi-hacmi           # paket içinde benzersiz
    topic: saksi              # kısa konu etiketi: isik, sulama, toprak, saksi, hasat...
    statement: "..."          # TEK bir iddia, kendi cümlelerinle
    sources: [kaynak-id]      # sources.yaml'daki en az bir kaynak
    sensitive: false          # sağlık/ilaç konusuysa true
```

- Bir olgu, bir iddia. Uzun paragraflar yerine kısa, ayrı olgular yaz; RAG bunları daha iyi bulur.
- Rakam veriyorsan kaynakta aynen geçtiğinden emin ol. Tahmin yürütme.
- Sağlık ve ilaç konularında `sensitive: true` işaretle. Ajan bu olgularda kesin doz vermez, uzmana yönlendirir.
- Emin olmadığın şeyi yazma. Bir boşluk bırakmak, kendinden emin bir yanlıştan iyidir.

## Kaynak kuralları

Her kaynağın bir **lisans kademesi** vardır ([RFC-0004](../docs/rfc/0004-veri-ve-kaynaklar.md)):

| Kademe | Örnek | Ne yapabilirsin |
|---|---|---|
| `open` | CC-BY, CC0, kamu malı | Özetle, atıf yap. `license` alanı zorunlu. |
| `free_copyrighted` | Kurum broşürü, blog | Sadece kendi cümlelerinle kısa olgular. Metin kopyalama. |
| `paywalled` | Ücretli dergi, kitap | Sadece künye ve `notes` içinde tek cümlelik kendi özetin. |

- `url` gerçekten açıp kontrol ettiğin bir adres olmalı. Yapay zekanın önerdiği linki açmadan ekleme.
- `accessed` tarihini tırnak içinde yaz: `"2026-12-14"`.
- Kişisel veri (konum, isim, fotoğraf) pakete girmez.

## Durumlar

`draft` (yazılıyor) → `review` (inceleme bekliyor) → `approved` (ajan kullanır). Yeni paketler `draft` başlar;
durumu yalnızca inceleyici ilerletir.

## Doğrulama

```sh
uvx --from check-jsonschema check-jsonschema --schemafile schemas/pack.schema.json packs/ekin/domates/pack.yaml
uvx --from check-jsonschema check-jsonschema --schemafile schemas/sources.schema.json packs/ekin/domates/sources.yaml
```

Ayrıntılı katkı süreci: [CONTRIBUTING.md](../CONTRIBUTING.md).
