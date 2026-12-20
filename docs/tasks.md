# Görevler

> Görev durumu, kabul kriterleri ve doğrulama sonuçlarının ana kaynağı.
> Tamamlanan görevler çoğaldığında `docs/tasks-archive.md` dosyasına taşınır.

## Kayıt şablonu

```markdown
### TASK-000 — Başlık
- Öncelik: Yüksek / Orta / Düşük
- Durum: Bekliyor / Devam ediyor / Engellendi / Tamamlandı / İptal
- Amaç ve kapsam:
- Kabul kriterleri:
  - [ ] ...
- Bağımlılıklar / engeller:
- İlgili dosyalar:
- Doğrulama sonucu: (çalıştırılan kontrol, sonuç, doğrulanmayan noktalar)
- Yayın durumu: Bilinmiyor / Yayınlanmadı / Yayınlandı / Uygulanamaz
```

Kimlikler sırayla verilir (`TASK-001`, `TASK-002`, …) ve yeniden kullanılmaz.

## Aktif görevler

### TASK-001 — PDF sıkıştıran masaüstü mini uygulaması (MVP)
- Öncelik: Yüksek
- Durum: Devam ediyor (kodlandı; kullanıcı kabul testi bekleniyor)
- Amaç ve kapsam: Sürükle-bırak veya dosya seçme ile PDF sıkıştıran,
  cross-platform Tauri uygulaması. Arayüz kullanıcının paylaştığı "Upload
  files" kart tasarımını örnek alır. Diğer dosya türleri kapsam dışı.
- Kabul kriterleri:
  - [x] Dosya bırakma alanı ve "Dosya Seç" düğmesi (çoklu seçim)
  - [x] PDF'ler sıkıştırılıp orijinalin yanına `-compressed` ekiyle yazılır;
        orijinal değiştirilmez
  - [x] Hafif / Dengeli / Güçlü seviye seçimi
  - [x] Listede önceki/sonraki boyut, kazanç yüzdesi, hata ve "küçültülemedi" durumu
  - [x] "Klasörde göster" ve listeden kaldırma
  - [x] Sıkıştırma sırasında satır altında aşama ve yüzde gösteren ilerleme
        çubuğu (kullanıcı isteği, 2026-10-08)
  - [x] Footer imzası: "Bu uygulama Mehmet Akar tarafından geliştirilmiştir.";
        isim <https://www.mehmetakar.com.tr> adresine sistem tarayıcısında
        açılan link (kullanıcı isteği, 2026-10-08)
  - [x] Kullanıcı gerçek pencerede taranmış PDF denedi (16 MB → 3,6 MB);
        ilk denemedeki yavaşlık [BUG-003](solutions.md) ile giderildi
  - [ ] Windows dışı platformlarda derleme denendi
- Bağımlılıklar / engeller: macOS/Linux makinesi yok.
- İlgili dosyalar: `ui/`, `src-tauri/src/pdf.rs`, `src-tauri/src/lib.rs`,
  `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`
- Doğrulama sonucu (2026-10-08, Windows 11):
  - `cargo test`: 4 test geçti (sentetik PDF küçültme/ölçekleme, ilerleme
    sırası, seviye sıralaması, çıktı adının üzerine yazmaması).
  - `cargo clippy --all-targets`: uyarı yok.
  - `real_samples` (ignored test): Edge ile üretilmiş 3 sayfalık fotoğraflı
    PDF 2.950.978 B → 869.534 (Hafif) / 427.259 (Dengeli) / 204.114 (Güçlü);
    6 sayfalık metin ağırlıklı PDF 268.160 B → ~247 KB. Sayfa sayıları korundu;
    tüm çıktılar PDFium ile hatasız render edildi, Güçlü seviyede görsel olarak
    kayda değer bozulma gözlenmedi.
  - Arayüz, Tauri API'leri taklit edilerek tarayıcıda açık/koyu temada
    kontrol edildi.
  - `npm run dev` penceresinde CDP ile: 31 MB sentetik tarama 4,4 sn'de
    2,5 MB; ilerleme çubuğu ekran görüntüsüyle doğrulandı.
  - Kullanıcı yerel pencerede kendi taramasını sıkıştırdı (sonuç geldi).
    Sürükle-bırak mı dosya seçici mi kullanıldığı ve "Klasörde göster"
    düğmesi ayrıca doğrulanmadı.
  - `npm run build` (yükleyici üretimi) çalıştırılmadı.
- Yayın durumu: Yayınlanmadı

### TASK-002 — PNG, JPG/JPEG, WebP ve MP4 desteği
- Öncelik: Yüksek
- Durum: Devam ediyor (kodlandı; kullanıcı kabul testi bekleniyor)
- Amaç ve kapsam: Mevcut uygulamaya görsel ve MP4 sıkıştırma eklemek. MP4
  için sistemdeki FFmpeg kullanılır; yoksa kurulum yardımı sunulur
  ([ADR 0003](decisions/0003-mp4-icin-sistem-ffmpeg.md)).
- Kabul kriterleri:
  - [x] JPG/JPEG, PNG, WebP, MP4 seçilebilir/bırakılabilir; diğerleri
        "Desteklenmeyen dosya türü"
  - [x] Üç seviye her türde anlamlı farklılık gösterir
  - [x] FFmpeg yoksa uyarı + "FFmpeg'i yükle" / "Tekrar kontrol et";
        kurulunca bekleyen videolar otomatik işlenir
  - [x] Video için ilerleme çubuğu
  - [ ] Düzeltilmiş kurulum penceresiyle gerçek winget kurulumu kullanıcı
        tarafından görüldü
  - [ ] macOS/Linux kurulum yardımı denendi
- İlgili dosyalar: `src-tauri/src/{common,raster,video,lib}.rs`, `ui/`,
  `src-tauri/capabilities/default.json`
- Doğrulama sonucu (2026-10-08, Windows 11):
  - `cargo test`: 12 test geçti (raster 6, video ayrıştırma 2, pdf 3,
    common 1); `cargo clippy --all-targets` uyarısız. Elle çalıştırılan
    `new_console_runs_command` (ignored) geçti.
  - Uygulamada (CDP ile, Dengeli): JPG 529 KB → 192 KB, yüksek kaliteli JPG
    701 → 214 KB, WebP 250 → 51 KB, PNG 189 → 167 KB ve 113 → 76 KB
    (kayıpsız), `.txt` reddedildi. Çıktılar görsel olarak kontrol edildi.
  - MP4 (sistemdeki FFmpeg 8.1.1, libx264): 1080p 12 sn 18,7 MB → 5,9 MB
    (Dengeli, 1080p korunur) ve 0,9 MB (Güçlü, 1280×720); dikey 1080×1920 →
    720×1280; sessiz video işlendi; süre ve ses akışı ffprobe ile doğrulandı.
  - FFmpeg yok → kuruluyor → hazır akışı, IPC yanıtları CDP `Fetch` ile
    taklit edilerek ekran görüntüleriyle doğrulandı.
  - Test sırasında yanlışlıkla gerçek `install_ffmpeg` çalıştı ve kullanıcının
    winget'le kurulu Gyan.FFmpeg paketini 9.0.2'ye yükseltti; aynı çalıştırma
    pencere hatasını ortaya çıkardı ([BUG-004](solutions.md)).
- Yayın durumu: Yayınlanmadı

### TASK-003 — Sekmeler: Sıkıştırma ve Dönüştür (PNG ↔ WebP)
- Öncelik: Yüksek
- Durum: Devam ediyor (kodlandı; kullanıcı kabul testi bekleniyor)
- Amaç ve kapsam: Mevcut ekran "Sıkıştırma" sekmesi olur; yeni "Dönüştür"
  sekmesinde şimdilik yalnızca PNG → WebP ve WebP → PNG.
- Kabul kriterleri:
  - [x] Üstte "Sıkıştırma" ve "Dönüştür" sekmeleri; mevcut işlevler korunur
  - [x] Dönüştür: PNG → WebP / WebP → PNG seçimi, bırakma alanı, dosya seçici
        (seçili türe filtreli), ilerleme ve sonuç satırları
  - [x] PNG → WebP için "Kayıpsız" seçeneği (varsayılan açık; kapalıyken q90)
  - [x] Yanlış türde dosya açıklayıcı hatayla reddedilir; var olan dosyanın
        üzerine yazılmaz
- İlgili dosyalar: `src-tauri/src/convert.rs`, `src-tauri/src/lib.rs`,
  `src-tauri/src/common.rs` (`unique_sibling`), `ui/`
- Doğrulama sonucu (2026-10-08, Windows 11):
  - `cargo test`: 16 test geçti (convert 4 yeni: kayıpsız piksel eşliği +
    alfa, kayıplı geçerlilik, WebP → PNG piksel eşliği, yanlış tür ve üzerine
    yazmama); clippy uyarısız.
  - Uygulamada (CDP): PNG → WebP kayıpsız 189 → 129 KB ve 113 → 36 KB,
    kayıplı 189 → 28 KB (`page (2).webp`, mevcut dosya korundu); WebP → PNG
    250 KB → 1,7 MB (fotoğraf içerik, beklenen); JPG reddedildi. Sekmeler ve
    seçenekler ekran görüntüsüyle kontrol edildi; sıkıştırma sekmesi
    regresyonu (JPG, PDF) geçti.
  - Klavye ile sekme gezinme (ok tuşları) ve gerçek sürükle-bırak elle
    denenmedi.
- Yayın durumu: Yayınlanmadı

### TASK-004 — GitHub Release: Windows .exe ve macOS .dmg
- Öncelik: Yüksek
- Durum: Tamamlandı
- Amaç ve kapsam: `v*` etiketiyle GitHub Actions üzerinde Windows (NSIS
  `.exe`) ve macOS (universal `.dmg`) yükleyicilerini derleyip GitHub
  Release'e yüklemek. Kod imzalama kapsam dışı.
- Kabul kriterleri:
  - [x] `.github/workflows/release.yml` (tauri-action v1, taslak release)
  - [x] Yerel Windows release derlemesi ve duman testi
  - [x] CI'da iki platform da başarılı, iki yükleyici release'e yüklendi
  - [x] Release yayınlandı (taslaktan çıkarıldı)
- İlgili dosyalar: `.github/workflows/release.yml`, `src-tauri/tauri.conf.json`
- Doğrulama sonucu (2026-10-08):
  - `npx tauri build --bundles nsis` yerelde başarılı:
    `Compression_0.1.0_x64-setup.exe` (2,73 MiB), release derlemesi 3 dk 49 sn.
  - Release `compression.exe` tek başına çalıştırıldı (CDP): arayüz
    `http://tauri.localhost/`'tan yüklendi, `ffmpeg_status` ve JPG
    sıkıştırma çalıştı. Geliştirme penceresi açıkken ikinci örnek
    WebView2 `0x8007139F` ile açılmadı ([BUG-005](solutions.md)).
  - CI çalıştırması 37763764660 (`v0.1.0` etiketi, commit `dd98502`):
    windows-latest ve macos-latest (universal) işleri başarılı.
    Yüklenenler: `Compression_0.1.0_x64-setup.exe` (2,72 MB),
    `Compression_0.1.0_universal.dmg` (6,6 MB).
  - Release 2026-10-08 10:42 UTC'de yayınlandı:
    <https://github.com/mehmetakarim/compression/releases/tag/v0.1.0>
  - **Doğrulanmadı:** `.dmg` gerçek bir Mac'te açılmadı; CI'dan indirilen
    `.exe` yükleyici bu makinede kurulmadı (yalnızca yerel derleme test edildi).
    Yükleyiciler imzasız (SmartScreen / Gatekeeper uyarısı beklenir).
- Yayın durumu: Yayınlandı (v0.1.0)

### TASK-005 — Dönüştür: MP4 → M4A / MP3 / WAV / FLAC
- Öncelik: Yüksek
- Durum: Devam ediyor (kodlandı ve doğrulandı; kullanıcı kabul testi bekleniyor)
- Amaç ve kapsam: Dönüştür sekmesine MP4'ten ses çıkarma. Kullanıcı isteği:
  kalite kaybı olmadan, dosya boyutu büyümeden.
- Netleştirilen çelişki (kullanıcıyla, 2026-12-20): MP3 her zaman kayıplıdır
  (kaynak AAC ise yeniden kodlama gerekir); WAV sıkıştırılamaz ve kısa/düşük
  bit hızlı videolarda MP4'ten büyük olabilir. Kullanıcı kararı:
  - MP3: LAME VBR V0 (en yüksek VBR). Kaynak ses zaten MP3 ise kopyalanır
    (kayıpsız).
  - WAV: üretilir; orijinalden büyükse satırda "büyüdü" uyarısı gösterilir.
  - Ek seçenek: MP4 → FLAC (kayıpsız + sıkıştırılmış).
- Kabul kriterleri:
  - [x] Dönüştür sekmesinde MP4 → MP3 / WAV / FLAC seçenekleri
  - [x] Örnekleme hızı ve kanal sayısı korunur; bit derinliği kaynağa göre
        (kayıplı kaynakta 16-bit, kayıpsız 24-bit kaynakta 24-bit)
  - [x] Çıktı orijinalden büyükse açık uyarı; var olan dosyanın üzerine yazılmaz
  - [x] FFmpeg yoksa Dönüştür sekmesinde de kurulum yardımı
  - [x] İlerleme çubuğu; sessiz videoda açıklayıcı hata
  - [x] MP4 → M4A: ses yeniden kodlanmadan kopyalanır (kullanıcı isteği,
        2026-12-20; "kayıpsız ve büyümeyen" koşulunu sağlayan tek seçenek)
- İlgili dosyalar: `src-tauri/src/{audio,video,convert,lib,common}.rs`, `ui/`
- Doğrulama sonucu (2026-12-20, Windows 11, FFmpeg 8.1.1):
  - `cargo test`: 20 test geçti (audio 4 yeni); `cargo clippy --all-targets`
    uyarısız. Entegrasyon testleri FFmpeg yoksa kendini atlar.
  - Kayıpsızlık kanıtı (test): WAV ve FLAC çıktısının 16-bit PCM'e çözülmüş
    MD5'i kaynak MP4'ün sesiyle birebir aynı; MP3 sesli MP4'te MP3 çıktısı da
    aynı (akış kopyalandı). 48 kHz / stereo korundu, süre ±0,1 sn.
  - Uygulamada (CDP): 1080p 12 sn, AAC 256k video 12,7 MB → MP3 115 KB,
    WAV 2,2 MB, FLAC 165 KB. 60 sn düşük bit hızlı video 1,6 MB → MP3 916 KB,
    WAV 10 MB (%546 büyüdü, not gösterildi), FLAC 2,8 MB (%76 büyüdü, not
    gösterildi). MP4 olmayan dosya reddedildi.
  - FFmpeg yok akışı Dönüştür sekmesinde CDP `Fetch` taklidiyle doğrulandı
    (uyarı kutusu sekmeye taşındı, satır bekledi, "Tekrar kontrol et" sonrası
    dönüşüm tamamlandı). Kurulum komutu çağrılmadı.
  - Kullanıcı gerçek videosunu denedi (`rock2-manuel-crop.mp4`, 10,65 sn,
    AAC 253k, 365 KB): WAV 1,9 MB oldu. Neden: ses dosyanın ~%90'ı ve WAV
    sıkıştırmasız (48 kHz × 2 kanal × 16-bit). Aynı dosyada elle ölçüm:
    MP3 V0 318 KB, M4A kopya 333 KB, FLAC 1,1 MB. Bunun üzerine M4A eklendi.
  - M4A sonrası: `cargo test` 21 test geçti (yeni: M4A çıktısının çözülmüş
    MD5'i kaynakla aynı, video akışı yok, boyut videodan küçük); clippy
    uyarısız. Kullanıcının `npm run dev` penceresi yeni kodla yeniden derlendi
    (terminal çıktısı). **M4A arayüz üzerinden benim tarafımdan denenmedi**
    (pencere hata ayıklama portsuz açıktı).
  - **Doğrulanmadı:** M4A'nın kullanıcının videosuyla arayüzden denenmesi;
    24-bit kayıpsız kaynak yalnızca ayrıştırma düzeyinde test edildi;
    çok kanallı (5.1) ses denenmedi.
- Yayın durumu: Yayınlandı (v0.2.0)

### TASK-006 — v0.2.0 release
- Öncelik: Yüksek
- Durum: Tamamlandı
- Amaç ve kapsam: TASK-005 (MP4'ten ses çıkarma) dahil güncel kodu v0.2.0
  olarak yayınlamak; Windows `.exe` ve macOS universal `.dmg`.
- Kabul kriterleri:
  - [x] Sürüm 0.2.0 (`package.json`, `package-lock.json`,
        `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `Cargo.lock`)
  - [x] CI'da iki platform başarılı, iki yükleyici release'e yüklendi
  - [x] Release yayınlandı
- İlgili dosyalar: `.github/workflows/release.yml`
- Doğrulama sonucu (2026-12-20):
  - `cargo test` 21 test geçti (sürüm artışından sonra).
  - CI çalıştırması 50675034519 (`v0.2.0`, commit `0a1b5bc`): windows-latest
    ve macos-latest (universal) başarılı. Yüklenenler:
    `Compression_0.2.0_x64-setup.exe` (2,75 MB),
    `Compression_0.2.0_universal.dmg` (6,64 MB).
  - Release 2026-12-20 20:31 UTC'de yayınlandı ("Latest"):
    <https://github.com/mehmetakarim/compression/releases/tag/v0.2.0>
  - **Doğrulanmadı:** CI yükleyicileri indirilip kurulmadı; `.dmg` gerçek
    bir Mac'te açılmadı. Yükleyiciler imzasız.
- Yayın durumu: Yayınlandı (v0.2.0)

## Tamamlanan görevler

Yok.
