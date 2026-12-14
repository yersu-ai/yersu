# Contributing to Yersu / Yersu'ya katkı

Yersu imece ruhuyla büyüyen bir proje. Kod yazmasan da katkı verebilirsin; aslında en değerli katkılar bilgi
paketleri. Bu rehber Türkçedir; İngilizce sorular da memnuniyetle karşılanır (issues are welcome in English too).

## Katkı türleri

| Ne | Nerede | Kod gerekir mi |
|---|---|---|
| Bilgi paketi (bitki/hayvan bilgisi, kaynaklı) | `packs/` | Hayır |
| Değerlendirme sorusu | `eval/questions.toml` | Hayır |
| Hata bildirimi, öneri | GitHub issues | Hayır |
| Tasarım önerisi | `docs/rfc/` | Hayır |
| Rust kodu | `crates/` | Evet |
| Python (veri/ML) | `ml/` | Evet |

## 1. Bilgi paketi katkısı

Rehber: [packs/README.md](packs/README.md). Özet:

1. `packs/<ekin|hayvan>/<id>/` altında `pack.yaml` ve `sources.yaml` oluştur veya mevcut pakete ekle.
2. Önce kaynakları yaz, sonra olguları. Her olgu tek bir iddia, kendi cümlelerinle ve en az bir kaynakla.
3. Kaynağın lisans kademesini dürüstçe seç (`open`, `free_copyrighted`, `paywalled`); kurallar
   [RFC-0004](docs/rfc/0004-veri-ve-kaynaklar.md). Telifli metni kopyalama.
4. Linkleri kendin açıp kontrol et. Yapay zekanın önerdiği bir kaynağı doğrulamadan ekleme.
5. Sağlık ve ilaç konularını `sensitive: true` ile işaretle, kesin doz yazma.
6. Şemaya karşı doğrula (komut packs/README.md içinde) ve pull request aç. Paket `draft` durumunda başlar.

**Paket incelemesinde bakılanlar:** her olgunun kaynağı var mı, kaynak gerçekten bunu söylüyor mu, lisans kademesi
doğru mu, metin kopyalanmış mı, kişisel veri var mı.

## 2. Kod katkısı

1. Büyük bir değişiklikse önce issue aç. Yeni crate, ağır bağımlılık veya şema değişikliği RFC gerektirir.
2. Kurallar: [AGENTS.md](AGENTS.md) (kod stili, bağımlılık yönü, yasaklar).
3. Göndermeden önce:
   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   (cd ml && uv sync --locked)      # ml/ değiştiyse
   ```
4. Commit mesajları [Conventional Commits](https://www.conventionalcommits.org/) biçiminde:
   `feat(tools): ...`, `fix(core): ...`, `docs(rfc): ...`, `chore: ...`, `ci: ...`.
5. Şema değiştiyse Rust tipini aynı commit'te güncelle.

## 3. RFC süreci

Önemli kararlar RFC ile alınır: [RFC-0000](docs/rfc/0000-rfc-sureci.md). Kısaca: `docs/rfc/NNNN-kisa-ad.md`
dosyasını şablona göre `Taslak` durumunda yaz, pull request aç, tartışma PR'da olur, kararı proje sahibi verir.

## Yapay zeka araçlarıyla katkı

Yapay zeka kullanabilirsin. Şartlar ([RFC-0005](docs/rfc/0005-ai-destekli-gelistirme.md)): çıktıyı okumuş ve
anlamış ol, testler geçsin, paketlerdeki her kaynak ve link senin tarafından doğrulanmış olsun.

## Lisans

Katkıların [Apache-2.0](LICENSE) lisansı altında yayınlanır. Pull request açarak buna onay vermiş olursun.
