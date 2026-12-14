# RFC 0003: Model Stratejisi

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet

Yersu tek bir taban model ve görev/alan başına eğitilen LoRA adaptörlerinden
oluşan bir model ailesi kullanır. LoRA, taban modelin ağırlıklarını değiştirmeden
yanına eklenen küçük bir "eklenti"dir; böylece alan başına ayrı tam model
eğitmek ve saklamak gerekmez. Modeller Ollama ile yerel çalışır ve Hugging
Face'te `yersu/` organizasyonu altında yayınlanır. Taban model seçimi
varsayımlarla değil, yersu-eval ölçümleriyle yapılır. Fine-tuning en son
adımıdır: önce RAG ve araçlar kurulur.

## Motivasyon

Hedef donanım Apple M2 Pro ve 16 GB birleşik bellek. Bu bellek işletim
sistemi, uygulama, embedding modeli ve dil modeli arasında paylaşılır;
dolayısıyla model seçimi bir bellek bütçesi problemidir. Alanlar çoğaldıkça
(balkon tarımı, keçi, görüntü işleme) her alan için ayrı tam model tutmak
hem disk hem bellek hem bakım maliyeti olarak büyür. Tek taban model +
LoRA ailesi bu maliyeti küçük tutar.

Ayrıca projenin kaynaklı bilgi ilkesi gereği bilgi modelin ağırlıklarına
gömülmemelidir: bilgi paketlerden (RAG) ve araçlardan, kaynağıyla gelir
(bkz. [RFC-0004](0004-veri-ve-kaynaklar.md)). Modelin işi bu bilgiyi doğru
kullanmak, araç çağırmak ve Türkçe, sade anlatmaktır.

## Tasarım

### Tek taban model ve LoRA ailesi

- Bir taban model seçilir; alan/görev başına LoRA adaptörleri eğitilir.
- İsimlendirme: `yersu-<alan>-<boyut>`. Örnekler: `yersu-balkon-12b`,
  `yersu-keci-12b`.
- Yayın: Hugging Face'te `yersu/` organizasyonu altında.
- Model kartları ve Ollama Modelfile'ları depoda `models/` altında tutulur;
  her yayınlanan modelin kartı ve çalıştırma tarifi depoda izlenebilir olur.

### Aday taban modeller

İki aday var. Aşağıdaki özellikler beklentidir, ölçülmüş sonuç değildir;
kesin seçim yersu-eval sonuçlarıyla yapılacaktır.

- Gemma 4 12B: Türkçe ve çok modlu (görüntü vb.) girişte güçlü olması
  beklenir. İleride kamera fazı için avantaj olabilir.
- Qwen3.5-9B: hızlı olması ve tool calling (araç çağırma) konusunda güçlü
  olması beklenir. Ajan döngüsü için avantaj olabilir.

TODO: adayların lisansları ve güncel sürümleri doğrulanacak; taban model
lisanslarının türetilmiş modellere etkisi açık sorulardadır.

### Değerlendirme odaklı seçim (yersu-eval)

yersu-eval şunları ölçer:

- Türkçe tarım sorularında cevap kalitesi (30 soruluk set, Faz 1).
- Tool calling doğruluğu: doğru araç, doğru parametrelerle çağrılıyor mu?
- Kaynak gösterme: cevaplar paket kaynaklarına dayanıyor mu?
- Uydurma oranı: kaynaksız link, fiyat, rakam üretiyor mu?
- Gecikme: cevap süresi.
- Bellek kullanımı: 16 GB bütçesine sığıyor mu?

Aday modeller aynı soru seti ve aynı araçlarla karşılaştırılır; kazanan
taban model olur. Ölçütlerin ağırlıkları (ör. uydurma oranı mı gecikme mi
daha önemli) açık sorudur.

### Sıralama: önce RAG ve araçlar, fine-tuning en sona

Fine-tuning bilgi eklemek için zayıf ve pahalı bir yöntemdir; ezberlenen
bilgi bayatlar ve kaynağı gösterilemez. Bu yüzden bilgi RAG'den kaynaklı
gelir. Fine-tuning ancak şu amaçlarla ve ancak eval bunu gerekli gösterirse
yapılır:

- Üslup: sade, Türkçe, teknik olmayan okurun anlayacağı anlatım.
- Araç kullanma formatı: tool calling çağrılarının tutarlılığı.
- Türkçe tarım terminolojisi.

Yani sıra: RAG + araçlar kurulur, eval çalıştırılır, eksik ancak bu üç
alandaysa LoRA eğitimi gündeme gelir.

### Bellek bütçesi

16 GB birleşik bellekte şunların birlikte sığması gerekir: işletim sistemi,
Yersu uygulaması, embedding modeli ve 4-bit nicemlenmiş (quantized) 9-12B
sınıfı bir dil modeli. Nicemleme, model ağırlıklarını daha az bit ile
saklayarak bellek ihtiyacını düşürür. Kesin GB rakamı bu RFC'de verilmez;
gerçek kullanım yersu-eval'in bellek ölçümüyle belirlenir ve bütçe aşımları
model/nicemleme seçimine geri bağlanır.

## Alternatifler

- Tek büyük model (alan ayrımı yok): bakımı kolay ama 16 GB bütçesine sığması
  zor; alanlara göre uyarlanamaz.
- Bulut API: güçlü modeller ama veri cihazdan çıkar, internet zorunlu olur;
  yerellik ilkesine aykırı ([RFC-0001](0001-vizyon.md)).
- Her alan için ayrı tam model: alan başına eğitim ve saklama maliyeti
  yüksek; LoRA ailesi aynı işi çok daha küçük dosyalarla görür.
- Sadece prompt mühendisliği (fine-tuning yok): en ucuz yol ve ilk
  aşamada fiilen bu yapılır, yani reddedilmiş değil, başlangıç noktasıdır.
  Eval üslup veya araç formatı eksiği gösterirse üstüne LoRA eklenir.

## Açık sorular

- Embedding modeli hangisi olacak? Türkçe başarısı ve bellek ayak izi
  nasıl ölçülecek? TODO: aday listesi çıkarılacak.
- Nicemleme seviyesi ne olacak (4-bit varsayımı yeterli mi, daha yüksek
  hassasiyet gerekli mi)?
- LoRA eğitimi MLX ile mi, başka bir araçla mı yapılacak?
- Taban model lisansları (Gemma lisansı vb.) türetilmiş modellerin
  yayınını ve adlandırmasını nasıl etkiler? TODO: lisans metinleri
  incelenecek.
- Eval ölçütlerinin ağırlıkları ne olacak?
