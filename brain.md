# brain.md — Güncel Çalışma Durumu

> Kısa tutulur (≈50–100 satır). Günlük değildir; eski durumlar ilgili kayda
> taşınır. Kurallar: [AGENTS.md](AGENTS.md)

## Son güncelleme

2026-12-20 23:35 (UTC+03:00)

## Git

- Aktif branch: `main` → `origin/main` (<https://github.com/mehmetakarim/compression>)
- Referans commit: `0a1b5bc` (Sürüm 0.2.0), etiket `v0.2.0`
- Yayınlanan sürüm: <https://github.com/mehmetakarim/compression/releases/tag/v0.2.0>

## Çalışma ağacı (son kontrol)

Temiz; v0.2.0 release sonuçları commit edilip push edildi. `.claude/` Git dışı.

## Proje durumu

Tauri 2 + Rust masaüstü uygulaması: "Sıkıştırma" (PDF, JPG, PNG, WebP, MP4)
ve "Dönüştür" (PNG ↔ WebP, MP4 → M4A/MP3/WAV/FLAC) sekmeleri. Ayrıntı: [docs/architecture.md](docs/architecture.md).

## Aktif hedef

Henüz yeni aktif görev seçilmedi. v0.2.0 yayınlandı
([TASK-006](docs/tasks.md)).

## Tamamlanan son anlamlı aşama

Dönüştür sekmesine MP4'ten ses çıkarma eklendi (`audio.rs`). MP3: VBR V0,
kaynak MP3 ise kopya; WAV/FLAC kayıpsız (MD5 ile kanıtlandı). Çıktı büyürse
satırda turuncu uyarı ve not. FFmpeg uyarı kutusu artık isteğin geldiği
sekmede gösteriliyor. Kullanıcı WAV'ın büyüdüğünü görünce M4A eklendi
(AAC/ALAC akış kopyası: kayıpsız ve her zaman videodan küçük).

## Devam eden işler

- Yok.

## Engeller ve açık sorunlar

- [ADR 0002](docs/decisions/0002-pdf-sikistirma-motoru.md) "Önerildi":
  saf Rust motoru için kullanıcı onayı bekleniyor.
- CMYK/Indexed görseller, JPX/JBIG2 ve şifreli PDF'ler desteklenmiyor.
- Flate ile saklanan keskin grafikler JPEG'e çevrilince bozulabilir.

## Son doğrulamalar

- `cargo test` 21/21 geçti; `cargo clippy --all-targets` uyarısız (2026-12-20).
- MP4 → MP3/WAV/FLAC uygulama içinde doğrulandı (sonuçlar TASK-005'te).
- PNG ↔ WebP dönüştürme uygulama içinde doğrulandı (sonuçlar TASK-003'te).
- JPG/PNG/WebP/MP4 uygulama içinde sıkıştırıldı (sonuçlar TASK-002'de).
- Makinede iki FFmpeg var: `C:\Users\Lenovo\.local\bin` (8.1.1, PATH'te
  önce; uygulama bunu kullanıyor) ve winget Gyan.FFmpeg 9.0.2 (test
  sırasında yanlışlıkla yükseltildi, bkz. BUG-004).
- 31 MB / 8 sayfalık sentetik tarama dev modda 4,4 sn (önce dakikalar).
- Fotoğraflı PDF 2,95 MB → 870 / 427 / 204 KB (Hafif/Dengeli/Güçlü);
  çıktılar PDFium ile render edildi, sayfa sayıları korundu.
- Arayüz tarayıcıda Tauri API taklidiyle açık/koyu temada kontrol edildi.
- İlerleme çubuğu gerçek pencerede CDP ekran görüntüsüyle doğrulandı.

## Henüz doğrulanmamış noktalar

- "Klasörde göster" düğmesi; sürükle-bırak ve dosya seçicinin ayrı ayrı.
- Düzeltilmiş `spawn_in_new_console` ile gerçek winget kurulum penceresi.
- v0.1.0 `.dmg`'nin gerçek bir Mac'te açılması; CI `.exe`'sinin kurulumu.
- Linux derlemesi (iş akışında yok).
- Kullanıcıların gerçek (taranmış, CMYK, büyük) PDF'leriyle davranış.

## Sonraki somut adım

Kullanıcıdan v0.2.0 yükleyicisini kurup Dönüştür → MP4 → M4A'yı gerçek bir
videoyla denemesini iste; geri bildirime göre yeni görev aç.

## Bağlantılar

- Görevler: [docs/tasks.md](docs/tasks.md)
- Kararlar: [docs/decisions/README.md](docs/decisions/README.md)
- Çözümler: [docs/solutions.md](docs/solutions.md)
- Mimari: [docs/architecture.md](docs/architecture.md)
