# RFC 0004: Veri ve Kaynaklar

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet

Yersu'nun bilgisi bilgi paketlerinden (`packs/`) ve araçlardan gelir; her
olgu en az bir kaynağa bağlanır. Bu RFC kaynakların lisans kademelerini,
kayıt şemasını, atıf kurallarını, ürün linklerinin doğrulanmasını ve kişisel
verinin korunmasını tanımlar. Temel kural: link, fiyat ve rakam asla
uydurulmaz; bir araç sonucunda olmayan URL çıktıya giremez.

## Motivasyon

Tarım tavsiyesi yanlış olduğunda gerçek zarar doğurabilir (yanlış sulama,
yanlış gübre, yanlış ilaç). Bu yüzden ajanın her bilgisinin denetlenebilir
bir kaynağı olmalıdır. İkinci sorun hukuki ve etiktir: kaynakların bir kısmı
açık lisanslı, bir kısmı ücretsiz ama telifli, bir kısmı ücret duvarı
(paywall) arkasında. Hepsini aynı şekilde kopyalamak lisans ihlali olur.
Kademeli bir lisans politikası, hem bilgi tabanını büyütmeyi hem de
kaynakların haklarına saygıyı mümkün kılar. Üçüncü sorun güvendir: kullanıcı,
verilen ürün linkinin gerçek ve fiyatın güncel olduğunu bilmelidir.

## Tasarım

### Kaynak lisans kademeleri

Her kaynak üç kademeden birine atanır (şemadaki değerler parantez içinde):

1. Açık lisanslı (`open`): CC-BY, CC-BY-SA, CC0, kamu malı ve açık lisanslı
   resmi yayınlar. Metin işlenebilir, pakete özetlenebilir; lisansın
   gerektirdiği atıf yapılır. CC-BY-SA gibi "aynı lisansla paylaş"
   koşullarının paket lisansına etkisi açık sorudur.
2. Ücretsiz ama telifli (`free_copyrighted`): ücretsiz erişilen ama açık
   lisansı olmayan kaynaklar (ör. kurum broşürleri, bloglar). Metin
   kopyalanmaz; kendi cümlelerimizle kısa olgular yazılır ve kaynağa atıf
   yapılır.
3. Paywall (`paywalled`): ücret duvarı arkasındaki kaynaklar. Yalnızca
   künye (başlık, yazar, yayıncı, yıl) ve kendi cümlelerimizle kısa bir
   özet tutulur; içerik kopyalanmaz, modele/RAG'e tam metin girmez.

### Kaynak kayıtları ve şema

Her olgu en az bir kaynağa bağlanır. Kaynaklar paket içinde
`packs/<kategori>/<ad>/sources.yaml` dosyasında tutulur; şema
`schemas/sources.schema.json` dosyasındadır ve Rust tipleriyle senkron
tutulur. Kayıt alanları:

| Alan | Açıklama |
|---|---|
| `id` | Kaynak kimliği (paket içinde benzersiz). |
| `title` | Kaynağın başlığı. |
| `url` | Varsa adresi. |
| `license_tier` | `open`, `free_copyrighted` veya `paywalled`. |
| `license` | Varsa SPDX benzeri lisans adı (ör. CC-BY-4.0). |
| `publisher` | Yayıncı. |
| `authors` | Varsa yazarlar. |
| `year` | Varsa yayın yılı. |
| `accessed` | Erişim tarihi, YYYY-MM-DD. |
| `notes` | Serbest notlar. |

### Atıf kuralları

- Ajan, cevabında kullandığı olguların kaynaklarını gösterir.
- Kaynak yoksa "bilmiyorum" der veya kullanıcıya sorar; boşluğu tahminle
  doldurmaz.
- Sağlık konularında (ilaç dozu vb.) kesin sayı verilmez, uzmana
  yönlendirilir ([RFC-0001](0001-vizyon.md)). Paketlerde bu tür olgular
  `sensitive: true` ile işaretlenir (`schemas/pack.schema.json`); ajan bu
  olgulardaki sayıları kullanıcıya kesin değer olarak vermez.
- `open` kademesindeki kaynaklarda `license` alanı zorunludur; şema bunu
  denetler.

### Link doğrulama

Ürün linkleri modelden değil, araçlardan gelir:

1. Ürün, SearXNG araması ile bulunur.
2. Link doğrulama aracı HTTP ile sayfanın erişilebilir olduğunu ve sayfa
   içeriğinin ürünle eşleştiğini kontrol eder.
3. Araç sonucunda olmayan URL çıktıya giremez.
4. Fiyat yalnızca araç sonucundan ve tarihiyle birlikte verilir
   ("... tarihinde görülen fiyat" gibi); fiyat tahmini yapılmaz.

Araçların mimarideki yeri için bkz. [RFC-0002](0002-mimari.md).

### Kişisel veri

- Yetiştirme günlüğü ve konum bilgisi cihazda kalır; dışarı gönderilmez.
- Bilgi paketlerine kişisel veri girmez: paketler genel, paylaşılabilir
  bilgi içerir; kullanıcının konumu, günlüğü veya fotoğrafları paket
  incelemesine ve yayına konu olamaz.

## Alternatifler

- Sadece açık lisanslı kaynak kullanmak: hukuken en temiz yol, ama Türkçe
  tarım bilgisinin önemli bir kısmı açık lisanslı değil; bilgi tabanı
  dar kalır. Kademe 2 ve 3, kopyalama olmadan atıfla bu boşluğu kapatır.
- Web'i canlı taramak (paket yok, her soruda arama): bilgi taze olur ama
  kaynak kalitesi denetlenemez, çevrimdışı çalışma bozulur ve uydurma
  riski artar. Paketler kürasyonlu bir çekirdek sağlar; canlı arama
  yalnızca ürün linki gibi araç işlerinde kullanılır.
- Kaynak göstermemek: daha akıcı cevaplar ama denetlenebilirlik ve güven
  biter; projenin kaynaklı bilgi ilkesine aykırıdır.

## Açık sorular

- Lisans kademesine kim karar verecek? Paket inceleyicisi rolü nasıl
  tanımlanacak, tek kişiyle mi başlayacak?
- Kırılan linklerin periyodik kontrolü nasıl yapılacak (sıklık, araç,
  kırık linkli olguların akıbeti)? TODO: karar verilecek.
- Türkiye'deki resmi tarım yayınlarının lisans durumu ne? TODO:
  yayıncı bazında araştırılacak, varsayım yapılmayacak.
- CC-BY-SA kaynaklardan türetilen özetler paket lisansını nasıl etkiler?
  Paketler ayrı lisansla mı, kaynakla aynı lisansla mı yayınlanacak?
