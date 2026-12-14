# RFC 0005: Yapay zeka destekli geliştirme

- Durum: Taslak
- Yazar: Kayra
- Tarih: 2026-12-14

## Özet

Yersu tek kişiyle başlıyor ve geliştirmenin önemli kısmı yapay zeka ajanlarıyla yapılıyor. Bu RFC rolleri
(Kayra, Claude Code, Qwen Code), işin nasıl bölündüğünü, Qwen'e iş devretme protokolünü ve güvenlik sınırlarını
tanımlar.

## Motivasyon

- Ajanlar hızlıdır ama denetimsiz bırakılırsa tutarsız mimari, uydurma bilgi ve geri alınması zor işlemler üretebilir.
- Büyük ve pahalı bir model (Claude) her işi yaparsa bağlam ve token israf olur. Ucuz bir işçi model (Qwen) toplu
  işleri yapar, pahalı model planlar ve denetler.
- Proje sahibi öğreniyor. Süreç, kararların ve derslerin yazılı kalmasını sağlamalı.

## Tasarım

### Roller

| Rol | Kim | Sorumluluk |
|---|---|---|
| Ürün sahibi | Kayra | Karar verir, onaylar, öğrenir. Push, silme, dış servise yazma onayı yalnızca onda. |
| Orkestratör | Claude Code | Planlama, mimari, RFC'ler, şemalar, görev tanımları, inceleme, test/lint, commit. |
| İşçi | Qwen Code (`qwen` CLI, headless) | Toplu kod, boilerplate, testler, refactor, çeviri, veri dönüştürme, uzun taslaklar. |

Ortak kurallar `AGENTS.md`'de, rol kuralları `CLAUDE.md` ve `QWEN.md`'de, adım adım rehberler `.claude/skills/`
altındadır.

### Ne devredilir, ne devredilmez

Devredilir: tanımı net, çıktısı kontrol edilebilir, hacimli işler.

Devredilmez:
- Küçük işler (görev dosyasını yazmak işin kendisinden uzun sürer).
- Hassas işler: ajan talimatları, ayarlar, sırlar, güvenlik.
- Mimari kararlar: şemalar, bağımlılık yönü, RFC'lerin son hali.
- Qwen'in uyacağı kuralları tanımlayan belgeler (bu RFC dahil).

Örnek (Faz 0.5): CONTRIBUTING.md ve packs/README.md taslakları devredilmedi, çünkü şemalara ve RFC sürecine
sıkı bağlıydılar; görev dosyası neredeyse belgenin kendisi kadar uzun olacaktı.

### Devretme protokolü

1. **Ön kontrol (oturum başına bir kez):** `qwen --help` ile bayrakları doğrula, kısa bir ping ile kimlik doğrulamayı
   test et. Çalışmıyorsa dur ve Kayra'ya bildir. (Not: qwen 0.30'da `-p` kullanımdan kalktı; prompt konumsal
   argüman olarak verilir.)
2. **Görev dosyası:** `.ai/tasks/NNN-kisa-ad.md`. Bölümler: amaç, okunacak dosyalar, dokunulabilecek dosyalar,
   kabul kriterleri, çalıştırılacak kontroller, yasaklar.
3. **Çalıştırma:** `scripts/qwen-task.sh .ai/tasks/NNN-kisa-ad.md`. Betik Qwen'i `--approval-mode auto-edit` ile
   çalıştırır (dosya düzenleyebilir, shell komutu çalıştıramaz), çıktıyı `.ai/runs/NNN.log`'a ekler ve Qwen'in çıkış
   kodunu döndürür. `.ai/runs/` git'e girmez.
4. **İnceleme:** Orkestratör `git status`/`git diff` ile dokunulan dosyaları görev dosyasıyla karşılaştırır, sonra
   `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` çalıştırır. Kabul eder ya da düzeltme notuyla geri
   gönderir. En fazla 2 tur; sonra kendisi düzeltir.
5. **Kayıt:** `.ai/delegation-log.md`'ye görev, sonuç, tur sayısı ve ders yazılır.

İnceleme kolaylığı için orkestratör, Qwen'i çalıştırmadan önce mevcut değişiklikleri stage eder; böylece Qwen'in
dokunduğu dosyalar ayrıca görünür.

### Güvenlik sınırları

- Qwen asla commit/push yapmaz; `.claude/`, `AGENTS.md`, `CLAUDE.md`, `QWEN.md`, `.env` ve sırlara dokunmaz.
- `auto-edit` modu shell erişimini kapatır; kontroller her zaman orkestratörde çalışır.
- Claude Code'un izinleri `.claude/settings.json`'da: `.env` okumak ve `rm -rf` yasak.
- Push, silme ve dış servise yazma her seferinde Kayra'nın onayını gerektirir.
- Ajan çıktısı da insan kodu gibi incelenir; "ajan yazdı" bir kabul gerekçesi değildir.

### Topluluk katkılarında yapay zeka

Katkıcılar yapay zeka kullanabilir. Şartlar: katkıcı çıktıyı okumuş ve anlamış olmalı, testler geçmeli, paketlerde
her olgu gerçek ve kontrol edilmiş bir kaynağa dayanmalı. Ajanın ürettiği kaynak veya link doğrulanmadan kabul edilmez.

## Alternatifler

- **Tek ajan (sadece Claude):** Daha basit, ama hacimli işlerde bağlam ve maliyet hızla büyür.
- **Ajanların doğrudan commit etmesi:** Daha hızlı, ama inceleme atlanır ve geri alma zorlaşır.
- **Qwen'e `yolo` modu:** Qwen kendi testlerini çalıştırabilirdi, ama komut erişimi riskli; kontrolleri orkestratör
  zaten çalıştırıyor.

## Açık sorular

- Qwen'in güvenli bir komut listesiyle (`cargo check` gibi) test çalıştırmasına izin verilmeli mi?
- Devretmenin maliyet/fayda ölçümü nasıl yapılacak (tur sayısı, düzeltme oranı)?
- Yerel Ollama modelleri de işçi olarak kullanılabilir mi?
