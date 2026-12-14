# RFC 0002: Mimari

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet

Yersu bir Rust cargo workspace'idir. Çekirdek (ajan döngüsü, araçlar, bilgi tabanı, yetiştirme günlüğü) Rust ile,
veri ve model eğitimi boru hattı Python (uv) ile yazılır. Bilgi `packs/` altındaki kaynaklı YAML paketlerinden gelir;
Rust ve Python aynı veri sözleşmesini `schemas/` altındaki JSON Schema dosyalarından okur. Modeller Ollama ile yerel
çalışır. Bu RFC dizin yapısını, crate'ler arası bağımlılık yönünü, veri akışını ve bellek bütçesini tanımlar.

## Motivasyon

- Hedef cihaz 16 GB birleşik belleğe sahip bir Apple M2 Pro. Belleğin büyük kısmı dil modeline gidecek; uygulamanın
  kendisi küçük ve öngörülebilir olmalı. Rust bunu sağlar.
- ML ekosistemi (ayrıştırma, embedding denemeleri, LoRA eğitimi) Python'da. İki dili ayıran net bir sınır, ikisinin de
  kendi güçlü yanında kalmasını sağlar.
- Katkıların çoğu kod değil bilgi paketi olacak ([RFC-0001](0001-vizyon.md)). Paket formatının kod gibi
  şemayla denetlenmesi gerekir.
- Ajanlar ve insanlar repoda neyin nerede olduğunu tek bir belgeden öğrenebilmeli.

## Tasarım

### Dizin yapısı

```
yersu/
├── crates/          Rust crate'leri (aşağıda)
├── packs/           kaynaklı bilgi paketleri: packs/<kategori>/<id>/{pack.yaml,sources.yaml}
├── schemas/         JSON Schema: pack, sources, tamga
├── ml/              Python (uv): ingest/ (kaynak toplama, ayrıştırma), finetune/ (LoRA)
├── models/          Ollama Modelfile'ları ve model kartları
├── eval/            değerlendirme soruları (questions.toml)
├── scripts/         yardımcı betikler (ör. qwen-task.sh)
├── docs/rfc/        RFC'ler
└── .ai/             yapay zeka devir görevleri ve kayıtları (RFC-0005)
```

Paket kategorileri şimdilik `ekin` (bitkiler) ve `hayvan`. İlk paket `packs/ekin/domates`.

### Crate'ler

| Crate | Tür | Görev | Yapmadığı |
|---|---|---|---|
| `yersu-types` | lib | Ortak sözlük: `Tool` trait'i, `ToolSpec`, `ToolOutput`, `ToolError`, `Source`, `LicenseTier`. | I/O yapmaz, mantık içermez. |
| `yersu-tools` | lib | Araçlar: iklim (Open-Meteo), güneş saati, ürün arama (SearXNG), link doğrulama. | Ajan döngüsünü bilmez. |
| `yersu-bitig` | lib | Bilgi tabanı (RAG): paket tipleri, paket yükleme, arama, `knowledge_search` aracı. | Model çağırmaz. |
| `yersu-tamga` | lib | Yetiştirme günlüğü: olay tipleri (`Event`), kayıt (`Entry`), saklama (`Journal`). | Model veya araç çağırmaz. |
| `yersu-core` | lib | Ajan döngüsü, araç kaydı (`ToolRegistry`), konuşma durumu, model istemcisi trait'i, URL koruması. | Araç, arama veya arayüz uygulamaz. |
| `yersu-cli` | bin (`yersu`) | Geliştirme için terminal arayüzü: `yersu chat`. | |
| `yersu-telegram` | bin | Telegram arayüzü. | |
| `yersu-eval` | bin | Model karşılaştırma: soru seti, tool calling testleri, ölçümler. | |

"Bitig" Göktürkçe "yazıt, kitap", "tamga" ise "damga, işaret" demektir.

### Bağımlılık yönü

Ok, "bağımlıdır" anlamına gelir (`A ──> B`: A, B'yi kullanır).

```
   yersu-cli     yersu-telegram     yersu-eval
        └──────────────┼──────────────┘
                       v
                  yersu-core ─────────────────┐
          ┌────────────┼────────────┐         │
          v            v            v         │
     yersu-tools  yersu-bitig  yersu-tamga    │
          │            │                      │
          └────────────┴──> yersu-types <─────┘
```

Kurallar:
- Bağımlılıklar yalnızca aşağıdan yukarıya akar; döngü yoktur.
- `yersu-tools`, `yersu-bitig`, `yersu-tamga` asla `yersu-core`'a bağımlı olmaz.
- `yersu-tamga` şimdilik `yersu-types`'a da bağımlı değildir; ihtiyaç doğarsa eklenebilir.

**Neden `yersu-types` var?** `Tool` trait'i core'da dursaydı, aracı uygulayan `yersu-tools` core'a bağımlı olmak
zorunda kalırdı ve "tools core'a bağımlı değil" kuralı bozulurdu. Trait'i tools'a koymak da `yersu-bitig`'i
(`knowledge_search` aracı sunar) tools'a bağımlı yapardı. Küçük, mantıksız bir "yaprak" crate bu iki sorunu da çözer.
Bu karar Faz 0.5'te Kayra ile alındı.

### Veri akışı

Bir sohbet turu (Faz 1+ hedefi):

1. Arayüz (`cli` veya `telegram`) kullanıcı mesajını `Agent::handle`'a verir.
2. `yersu-core` mesajı duruma ekler, model istemcisine (`ModelClient`, Ollama) mesajları ve araç tanımlarını
   (`ToolSpec`) gönderir.
3. Model ya cevap yazar ya da araç çağırır. Araç çağrısı `ToolRegistry` üzerinden ilgili `Tool::call`'a gider:
   iklim, güneş saati, ürün arama, link doğrulama veya `knowledge_search` (bitig).
4. Her `ToolOutput` içerik ve kaynak (`Source`) listesi taşır. Core, kaynaklardaki URL'leri `allowed_urls` kümesine
   ekler.
5. Model nihai cevabı yazar. **URL koruması:** cevapta `allowed_urls` dışında bir URL varsa cevap reddedilir veya
   URL çıkarılır ([RFC-0004](0004-veri-ve-kaynaklar.md)).
6. Kullanıcı bir olay bildirirse ("bugün suladım") core bunu `yersu-tamga` günlüğüne `Entry` olarak yazar.

Paket akışı (çevrimdışı):

```
kaynak (URL/PDF) ─ ml/ingest ─> taslak olgular ─ insan incelemesi ─> packs/*.yaml ─ şema doğrulama (CI)
                                                                          │
                                                       yersu-bitig: yükle, embed et, indeksle (LanceDB)
```

### Şemalar

- `schemas/pack.schema.json` ↔ `yersu_bitig::pack::Pack`
- `schemas/sources.schema.json` ↔ `yersu_types::source::{SourceList, Source}`
- `schemas/tamga.schema.json` ↔ `yersu_tamga::{Entry, Event}`

Şema ve Rust tipi aynı commit'te değişir. Rust testleri, şemadaki enum değerleriyle Rust enum'larının birebir
eşleştiğini denetler. Alan adları ve enum değerleri İngilizce; paket dizin ve kimlikleri (`ekin/domates`) Türkçedir.
Tarihler şimdilik metin olarak tutulur (`YYYY-MM-DD`, RFC 3339); tarih kütüphanesi seçimi açık soru.

### Bellek bütçesi

16 GB birleşik bellek şunlar arasında paylaşılır (rakamlar Faz 1'de ölçülecek, burada sıralama veriliyor):

1. İşletim sistemi ve diğer uygulamalar: en büyük belirsizlik.
2. Dil modeli (4-bit nicemlenmiş 9-12B): en büyük kalem ([RFC-0003](0003-model-stratejisi.md)).
3. Embedding modeli: küçük olmalı; dil modeliyle aynı anda bellekte durabilmeli.
4. Yersu süreçleri (Rust) ve LanceDB: küçük tutulur; yeni ağır bağımlılık RFC gerektirir.

Kurallar: aynı anda tek dil modeli yüklü olur; LoRA adaptörleri taban modeli kopyalamaz; Python boru hattı (eğitim,
ayrıştırma) ajanla aynı anda çalışmak zorunda değildir.

## Alternatifler

- **Tamamen Python:** ML ekosistemine doğrudan erişim, ama uzun süre çalışan ajan ve Telegram botu için bellek ve
  dağıtım daha zor. Python sadece çevrimdışı boru hattında kalıyor.
- **Tek crate:** Başlangıçta basit, ama bağımlılık yönü denetlenemez ve katkıcılar için sınırlar belirsizleşir.
- **`Tool` trait'i core'da ve adaptörler:** Döngüyü önler ama her araç için tekrar eden sarmalayıcı kod gerekir.
- **Trait'i `yersu-tools`'ta tutmak:** Crate sayısı azalır ama bitig'in araç sunması tools'a bağımlılık getirir.
- **Paketler için veritabanı:** Sürüm kontrolü, inceleme ve PR ile katkı zorlaşır. YAML + git seçildi.

## Açık sorular

- `Tool` trait'i asenkron mu olmalı? (tokio + `async-trait` veya kutulu future; `dyn Tool` uyumluluğu.) Araçlar ağ
  çağrısı yapacağı için muhtemelen evet; Faz 1'de karar.
- YAML okuyucu: `serde_yaml` artık bakımda değil; alternatifler değerlendirilecek.
- Tarih tipleri için `jiff` mi `chrono` mu?
- Embedding modeli ve LanceDB'nin Rust istemcisinin bellek ayak izi.
- Şema doğrulama CI'da hangi araçla yapılacak (Python `jsonschema` veya Rust)?
- Telegram botu ve CLI aynı süreç mi, ayrı süreçler mi?
