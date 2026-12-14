# 001: RFC 0001, 0003, 0004 taslakları

## Amaç
Aşağıdaki brife dayanarak üç RFC taslağı yaz. Dil: Türkçe, sade, teknik olmayan okur da anlayabilmeli.
Uzun tire (em dash, "—") karakterini **asla** kullanma; yerine virgül, iki nokta veya parantez kullan.

## Okunacak dosyalar
- AGENTS.md
- QWEN.md

## Dokunulabilecek dosyalar (sadece bunlar, hepsi yeni)
- docs/rfc/0001-vizyon.md
- docs/rfc/0003-model-stratejisi.md
- docs/rfc/0004-veri-ve-kaynaklar.md

## RFC şablonu (her dosya tam olarak bu başlıklarla)
```
# RFC NNNN: Başlık

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet
## Motivasyon
## Tasarım
## Alternatifler
## Açık sorular
```
"Tasarım" altında `###` alt başlıklar kullanabilirsin. Diğer RFC'lere `[RFC-0002](0002-mimari.md)` biçiminde bağlantı ver.

## Brif: proje
Yersu, tamamen yerel ve açık kaynak modellerle çalışan bir tarım asistanı/ajanıdır. Adı Orhun yazıtlarındaki
"Yer-Sub" (kutsal toprak ve su) kavramından gelir. GitHub: yersu-ai/yersu, Hugging Face: yersu, lisans Apache-2.0.
Tek kişi (Kayra, yazılım mühendisi; LLM, model eğitimi ve tarımda yeni) başlatıyor; gelir beklentisi yok.
Donanım: Apple M2 Pro, 16 GB birleşik bellek. Modeller Ollama ile yerel çalışır.

## Brif: 0001-vizyon.md
- Yersu nedir (bir paragraf).
- Neden başlandı: tarım bilgisi dağınık, çoğu kapalı veya buluta bağımlı; Türkçe, yerel çalışan ve kaynak gösteren bir
  tarım asistanı yok; çiftçinin verisi kendinde kalmalı.
- Motivasyon: gelir beklentisi yok; amaç üretimi kolaylaştırmak ve öğrenmek.
- Topluluk: tek kişilik başlangıç, topluluk katkısı vizyonu (imece ruhu). Katkıların çoğu kod değil, bilgi paketi
  (`packs/`) olacak.
- İlkeler: yerel (veri cihazda kalır, internet sadece araçlar için), kaynaklı (her bilgi kaynağa dayanır; link, fiyat,
  rakam asla uydurulmaz; araç sonucunda olmayan URL çıktıya giremez), açık (kod, paketler, model ağırlıkları açık).
  Sağlık konularında (ilaç dozu vb.) kesin sayı verilmez, uzmana yönlendirilir.
- İlk kullanım senaryosu: kullanıcı "domates yetiştirmek istiyorum" der; ajan konum, iklim, cephe, alan gibi koşulları
  toplar (bilmediğini sorar), ihtiyaçları çıkarır, gerçek ve doğrulanmış ürün linkleriyle malzeme listesi ve takvim
  üretir, sonra süreci yönetir (hatırlatma, günlük).
- Yol haritası (fazlar halinde): balkon tarımı (ilk hedef domates) → yetiştirme günlüğü ve sensörler → küçükbaş,
  özellikle keçi → kamera ile görüntü işleme → sağlık triyajı ve veteriner bulma → uzak gelecekte dron.
  Kısa vadeli teknik fazlar: Faz 0 temel ve RFC'ler, Faz 0.5 iskelet, Faz 1 yersu-eval (30 soru, tool calling testleri).
- Kapsam dışı: ticari ürün/abonelik, bulut API'lerine bağımlılık, kesin tıbbi/veterinerlik teşhisi, kaynaksız tavsiye,
  büyük ölçekli endüstriyel tarım (şimdilik).
- Riskler: yanlış tarım tavsiyesinin zarar vermesi, küçük yerel modellerin halüsinasyonu, 16 GB bellek sınırı,
  tek kişinin motivasyon/zaman sınırı, kaynak lisansları, topluluk oluşmaması. Her riske kısa bir önlem yaz.
- Açık sorular: örnek olarak "Topluluk iletişim kanalı ne olacak?", "Paket inceleme sürecini kim yürütecek?".

## Brif: 0003-model-stratejisi.md
- Tek taban model + görev/alan başına LoRA adaptörleri ailesi. İsimlendirme: `yersu-<alan>-<boyut>`, ör.
  `yersu-balkon-12b`, `yersu-keci-12b`. Hugging Face'te `yersu/` organizasyonu altında yayın.
- Adaylar: Gemma 4 12B (Türkçe ve çok modlu girişte güçlü) ve Qwen3.5-9B (hızlı, tool calling güçlü).
  Bu özellikleri "beklenti" olarak yaz, kesin ölçüm gibi sunma; seçim yersu-eval sonuçlarıyla yapılacak.
- Değerlendirme odaklı seçim: yersu-eval Türkçe tarım soruları, tool calling doğruluğu, kaynak gösterme, uydurma
  oranı, gecikme ve bellek kullanımı ölçer. Ölçüt ağırlıkları açık soru.
- Sıra: önce RAG + araçlar, fine-tuning en sona. Gerekçe: fine-tuning bilgi eklemek için zayıf ve pahalı, bilgi
  RAG'den kaynaklı gelmeli; fine-tuning ancak üslup, araç kullanma formatı ve Türkçe tarım terminolojisi için,
  eval bunu gerekli gösterirse yapılır.
- Bellek bütçesi: 16 GB birleşik bellekte işletim sistemi + uygulama + embedding modeli + 4-bit nicemlenmiş
  (quantized) 9-12B model sığmalı. Kesin GB rakamı verme; "ölçülecek" de ve ölçümü yersu-eval'e bağla.
- Model kartları ve Ollama Modelfile'ları `models/` altında tutulur.
- Alternatifler: tek büyük model, bulut API, her alan için ayrı tam model, sadece prompt mühendisliği.
- Açık sorular: embedding modeli seçimi, nicemleme seviyesi, LoRA eğitimi MLX ile mi başka araçla mı, taban
  model lisanslarının (Gemma lisansı vb.) türetilmiş modellere etkisi.

## Brif: 0004-veri-ve-kaynaklar.md
- Kaynak lisans kademeleri (şemadaki değerler parantez içinde):
  1. Açık lisanslı (`open`): CC-BY, CC-BY-SA, CC0, kamu malı, açık lisanslı resmi yayınlar. Metin işlenebilir,
     pakete özetlenebilir, lisansın gerektirdiği atıf yapılır. CC-BY-SA gibi "aynı lisansla paylaş" koşullarının
     paket lisansına etkisi açık soru.
  2. Ücretsiz ama telifli (`free_copyrighted`): ücretsiz erişilen ama açık lisansı olmayan kaynaklar (ör. kurum
     broşürleri, bloglar). Metin kopyalanmaz; kendi cümlelerimizle kısa olgular yazılır ve kaynağa atıf yapılır.
  3. Paywall (`paywalled`): sadece künye (başlık, yazar, yayıncı, yıl) ve kendi cümlelerimizle kısa özet; içerik
     kopyalanmaz, modele/RAG'e tam metin girmez.
- Her olgu en az bir kaynağa bağlanır (`packs/<kategori>/<ad>/sources.yaml`, şema: `schemas/sources.schema.json`).
  Kaynak kaydı alanları: id, title, url (varsa), license_tier, license (varsa SPDX benzeri ad), publisher,
  accessed (erişim tarihi, YYYY-MM-DD), notes.
- Atıf kuralları: ajan cevabında kullandığı olguların kaynaklarını gösterir; kaynak yoksa "bilmiyorum" der veya
  kullanıcıya sorar.
- Link doğrulama: ürün linkleri araçlarla (SearXNG araması + link doğrulama aracı) bulunur; HTTP ile erişilebilirlik
  ve sayfa içeriğinin ürünle eşleşmesi kontrol edilir; araç sonucunda olmayan URL çıktıya giremez; fiyat sadece
  araç sonucundan ve tarihiyle verilir.
- Kişisel veri: yetiştirme günlüğü ve konum cihazda kalır; paketlere kişisel veri girmez.
- Alternatifler: sadece açık lisanslı kaynak kullanmak, web'i canlı taramak, kaynak göstermemek.
- Açık sorular: lisans kademesine kim karar verir (paket inceleyicisi), kırılan linklerin periyodik kontrolü,
  Türkiye'deki resmi tarım yayınlarının lisans durumu.

## Kabul kriterleri
- Üç dosya da şablondaki başlıkların hepsini, bu sırayla içeriyor.
- Brifteki her madde ilgili RFC'de geçiyor.
- Dosyalarda "—" karakteri yok.
- Uydurma rakam, istatistik, link veya kaynak adı yok. Bilinmeyen yerde `TODO:` var.
- Her RFC yaklaşık 80-200 satır.

## Çalıştırılacak kontroller (inceleyen çalıştıracak)
- `grep -c '—' docs/rfc/000[134]-*.md` sonucu 0.

## Yasaklar
- Listede olmayan dosyaya dokunma. Git komutu çalıştırma. Dış kaynaktan bilgi ekleme.
