# RFC 0001: Vizyon

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet

Yersu, tamamen yerel ve açık kaynak modellerle çalışan bir tarım asistanı/ajanıdır.
Adı Orhun yazıtlarındaki "Yer-Sub" (kutsal toprak ve su) kavramından gelir.
Kullanıcıya Türkçe cevap verir, verdiği her bilgiyi bir kaynağa dayandırır ve
çiftçinin verisini cihazında tutar. Modeller Ollama ile yerel çalışır; hedef donanım
Apple M2 Pro ve 16 GB birleşik bellektir. Proje Apache-2.0 lisanslıdır;
GitHub'da yersu-ai/yersu, Hugging Face'te yersu organizasyonu altında geliştirilir.
İlk hedef, balkonda domates yetiştirmek isteyen bir kullanıcıya baştan sona eşlik etmektir.

## Motivasyon

Tarım bilgisi bugün dağınık durumda: forumlarda, broşürlerde, videolarda ve
uzmanların kafasında. Bu bilginin çoğu kapalı kaynak ya da bulut servislerine
bağımlı. Türkçe konuşan, internetsiz de çalışan ve her tavsiyesinin kaynağını
gösteren bir tarım asistanı yok. Oysa çiftçinin verisi (tarlası, konumu,
yetiştirme geçmişi) kendinde kalmalı; bir bulut servisinin veri tabanına değil.

Bu projeden gelir beklentisi yok. Amaç iki şey: üretimi kolaylaştırmak ve
öğrenmek. Projeyi tek kişi başlatıyor: Kayra, yazılım mühendisi; LLM, model
eğitimi ve tarım konularında yeni. Bu RFC'ler hem yol haritası hem öğrenme
notları işlevi görür.

Topluluk vizyonu imece ruhudur: bugün tek kişilik bir başlangıç, yarın ortak
bir bilgi havuzu. Katkıların çoğunun kod değil, bilgi paketi (`packs/`) olması
beklenir. Yani bir bahçıvanın domates takvimi, bir veterinerin keçi bakım
notları, kod yazmadan projeye değer katar. Paketlerin kaynak ve lisans
kuralları [RFC-0004](0004-veri-ve-kaynaklar.md) içinde tanımlanır.

## Tasarım

### İlkeler

1. Yerel: veri cihazda kalır. İnternet yalnızca araçlar için kullanılır
   (örneğin ürün araması ve link doğrulama). Model çıkarımı ve yetiştirme
   günlüğü yereldedir.
2. Kaynaklı: her bilgi bir kaynağa dayanır. Link, fiyat ve rakam asla
   uydurulmaz; bir araç sonucunda olmayan URL çıktıya giremez. Kaynak yoksa
   ajan "bilmiyorum" der ya da kullanıcıya sorar.
3. Açık: kod, bilgi paketleri ve model ağırlıkları açıktır. Herkes
   inceleyebilir, katkı verebilir, kendi cihazında çalıştırabilir.
4. Sağlık sınırı: sağlık konularında (ilaç dozu vb.) kesin sayı verilmez;
   kullanıcı bir uzmana yönlendirilir.

### İlk kullanım senaryosu

Kullanıcı "domates yetiştirmek istiyorum" der. Ajan sırayla:

1. Koşulları toplar: konum, iklim, cephe (balkonun güneş alma yönü), alan.
   Bilmediği her şeyi kullanıcıya sorar, varsaymaz.
2. Bu koşullardan ihtiyaçları çıkarır: saksı, toprak, tohum/fide, sulama,
   gübreleme gibi.
3. Gerçek ve doğrulanmış ürün linkleriyle bir malzeme listesi ve ekim-bakım
   takvimi üretir. Linkler araçlarla bulunur ve doğrulanır
   (bkz. [RFC-0004](0004-veri-ve-kaynaklar.md)).
4. Süreci yönetir: sulama ve gübreleme hatırlatmaları, yetiştirme günlüğü.

Mimari ayrıntılar [RFC-0002](0002-mimari.md) içindedir.

### Yol haritası

Alan fazları (sırayla):

1. Balkon tarımı, ilk hedef domates.
2. Yetiştirme günlüğü ve sensörler.
3. Küçükbaş hayvancılık, özellikle keçi.
4. Kamera ile görüntü işleme.
5. Sağlık triyajı ve veteriner bulma (teşhis değil, yönlendirme).
6. Uzak gelecekte dron.

Kısa vadeli teknik fazlar:

- Faz 0: temel ve RFC'ler (bu belgeler dahil).
- Faz 0.5: klasör ve crate iskeleti, şemalar (mantık yok; derlenen boş yapı).
- Faz 1: yersu-eval (30 soruluk Türkçe tarım soru seti ve tool calling
  testleri). Model seçimi bu değerlendirmeye dayanır
  (bkz. [RFC-0003](0003-model-stratejisi.md)).

### Kapsam dışı

- Ticari ürün veya abonelik.
- Bulut API'lerine bağımlılık.
- Kesin tıbbi veya veterinerlik teşhisi.
- Kaynaksız tavsiye.
- Büyük ölçekli endüstriyel tarım (şimdilik).

### Riskler ve önlemler

| Risk | Önlem |
|---|---|
| Yanlış tarım tavsiyesi zarar verir | Her olgu kaynağa bağlanır; sağlık konularında uzmana yönlendirme; eval ile uydurma oranı ölçülür. |
| Küçük yerel modeller halüsinasyon görür | Bilgi RAG ve araçlardan gelir, modelden değil; yersu-eval uydurma oranını ölçer. |
| 16 GB bellek sınırı | Küçük modeller, nicemleme ve tek model + LoRA stratejisi; bellek kullanımı eval ile ölçülür. |
| Tek kişinin motivasyon/zaman sınırı | Küçük fazlar, her fazda çalışan bir ürün; imece ile yük paylaşımı. |
| Kaynak lisansları | Lisans kademeleri ve inceleme süreci ([RFC-0004](0004-veri-ve-kaynaklar.md)). |
| Topluluk oluşmaması | Katkı eşiğini düşürmek: kod değil paket katkısı; sade katkı rehberi ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

## Alternatifler

- Bulut tabanlı bir asistan sarmalayıcı: daha güçlü modeller ama veri
  cihazdan çıkar, internet zorunlu olur, maliyet ve bağımlılık doğar.
  Yerel ve gizlilik ilkeleriyle çelişir.
- Sadece bir bilgi sitesi/wiki: ajanın koşullara göre kişiselleştirme,
  hatırlatma ve süreç yönetimi yetenekleri olmaz.
- Genel amaçlı bir asistanı tarıma uyarlama: Türkçe tarım terminolojisi,
  kaynak disiplini ve alan paketleri olmadan ilkeler garanti edilemez.

## Açık sorular

- Topluluk iletişim kanalı ne olacak? TODO: karar verilecek.
- Paket inceleme sürecini kim yürütecek? Tek kişiyle başlanıp topluluğa
  mı devredilecek?
- İlkelerden taviz vermemek için paket kabul ölçütleri nasıl somutlaştırılacak?
- Sensör ve kamera fazlarına geçiş için hangi eşikler (kullanıcı sayısı,
  eval başarısı) aranacak?
