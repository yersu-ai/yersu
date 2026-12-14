# eval/: değerlendirme soruları

`questions.toml`, aday modelleri karşılaştırmak için kullanılan Türkçe soru setidir. `crates/yersu-eval` bu dosyayı
okur, her soruyu Ollama'daki modellere yersu-core üzerinden sorar ve sonuçları `results/` altına yazar
(`results/` git'e girmez).

Ölçülenler ([RFC-0003](../docs/rfc/0003-model-stratejisi.md)): cevap kalitesi, tool calling doğruluğu, kaynak
gösterme, uydurma oranı, gecikme, bellek.

Kim katkı verir: herkes. Gerçek kullanıcıların soracağı sorular en değerlisi. Kurallar `questions.toml`'un başında ve
`.claude/skills/add-eval-question/SKILL.md` içinde. Kısaca: davranışı tarif et ("kaynak gösterir", "cephe sorar"),
kaynağı olmayan tarım rakamı yazma.
