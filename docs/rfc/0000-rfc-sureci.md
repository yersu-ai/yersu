# RFC 0000: RFC süreci

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet

Yersu'da önemli kararlar RFC (Request for Comments, "görüş isteği") belgeleriyle alınır. Bir RFC, bir değişikliğin
neden gerektiğini, nasıl yapılacağını ve hangi alternatiflerin neden seçilmediğini yazılı hale getirir. Bu belge
RFC'nin ne zaman gerektiğini, nasıl yazıldığını ve nasıl numaralandığını anlatır.

## Motivasyon

- Proje tek kişiyle başlıyor ama topluluğa açılacak. Kararların gerekçesi kişilerin aklında değil, repoda durmalı.
- Yapay zeka ajanları (Claude Code, Qwen Code) bu repoda çalışıyor. Ajanlar mimariyi konuşmalardan değil,
  RFC'lerden okur. Yazılı karar, ajanların tutarlı çalışmasının ön koşulu.
- Bir kararı yazmak, onu düşünmeye zorlar. "Alternatifler" bölümü acele kararları yakalar.

## Tasarım

### Ne zaman RFC gerekir

RFC gerekir:
- Yeni bir crate, yeni bir dış servis veya ağır bir bağımlılık (ör. vektör veritabanı, model çalıştırıcı).
- `schemas/` altındaki bir şemada geriye uyumsuz değişiklik.
- Model seçimi, fine-tuning kararı, bellek bütçesini etkileyen her şey.
- Ürün ilkelerini (yerel, kaynaklı, açık) etkileyen bir değişiklik.
- Yol haritasında yeni bir alana geçiş (ör. küçükbaş hayvancılık).

RFC gerekmez:
- Hata düzeltmeleri, testler, belge düzeltmeleri.
- Mevcut şemaya uyan yeni bir bilgi paketi (`packs/`). Paketler kendi inceleme sürecinden geçer, bkz. `CONTRIBUTING.md`.
- Bir RFC'nin zaten kararlaştırdığı işin uygulanması.

Emin değilsen önce bir GitHub issue aç ve sor.

### Numaralama ve dosya adı

- Dosya: `docs/rfc/NNNN-kisa-ad.md`. `NNNN` dört haneli, sıradaki boş numara. Kısa ad Türkçe, ASCII, tireli.
- `0000` bu belgedir. Numara bir kez verildi mi değişmez; reddedilen RFC'ler de silinmez.

### Şablon

```markdown
# RFC NNNN: Başlık

- Durum: Taslak
- Yazar: Ad
- Tarih: YYYY-MM-DD

## Özet
Bir paragraf: ne öneriliyor.

## Motivasyon
Hangi sorun çözülüyor, neden şimdi.

## Tasarım
Nasıl çalışacak. Veri akışı, tipler, şemalar, bellek etkisi.

## Alternatifler
Değerlendirilen diğer yollar ve neden seçilmedikleri.

## Açık sorular
Henüz cevabı olmayan sorular.
```

Dil Türkçedir. Kod, tip ve alan adları İngilizce kalır. Uzun tire karakteri kullanılmaz.

### Durumlar

| Durum | Anlamı |
|---|---|
| Taslak | Yazılıyor, tartışmaya açık. |
| Kabul | Karar verildi, uygulanabilir. |
| Uygulandı | Kodda karşılığı var. |
| Reddedildi | Kabul edilmedi; gerekçe belgeye eklenir. |
| Yerini aldı: NNNN | Daha yeni bir RFC bu kararı değiştirdi. |

### Süreç

1. RFC'yi `Taslak` durumunda bir pull request olarak aç.
2. Tartışma PR üzerinde olur. Değişiklikler aynı PR'a eklenir.
3. Karar verici (şimdilik proje sahibi Kayra) durumu `Kabul` veya `Reddedildi` yapar ve PR birleştirilir.
4. Uygulama ayrı PR'larla yapılır ve RFC'ye atıf verir. Bitince durum `Uygulandı` olur.
5. Kabul edilmiş bir RFC'de esaslı değişiklik gerekiyorsa yeni bir RFC yazılır; eski RFC'nin durumu
   `Yerini aldı: NNNN` olur. Yazım hatası gibi küçük düzeltmeler doğrudan yapılabilir.

Yapay zeka ajanları RFC taslağı yazabilir ama durumu değiştiremez; karar her zaman bir insanındır.
Ajanlar için adım adım rehber: `.claude/skills/write-rfc/SKILL.md`.

## Alternatifler

- **Sadece GitHub issue/discussion:** Kolay ama kararlar dağılır, ajanlar okuyamaz, zamanla kaybolur.
- **ADR (Architecture Decision Record):** Daha kısa bir format. Yersu'da kararlar sadece mimari değil (ürün ilkeleri,
  veri lisansları), ve "Motivasyon" ile "Açık sorular" bölümleri öğrenme sürecinde değerli. Bu yüzden RFC seçildi.
- **Hiç belge yazmamak:** Tek kişilik başlangıçta hızlı, ama topluluğa açılırken ve ajanlarla çalışırken pahalı.

## Açık sorular

- Topluluk büyüdüğünde karar verici kim olacak (ör. küçük bir çekirdek ekip)?
- Bir RFC ne kadar süre yorum için açık kalmalı?
