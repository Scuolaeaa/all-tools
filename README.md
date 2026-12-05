# Toolbox

Hepsi bir arada masaüstü araç uygulaması: Rust (Tauri 2) + Svelte 5.

## İndir (Windows)

[**Toolbox_0.1.0_x64-setup.exe**](release/Toolbox_0.1.0_x64-setup.exe) (~9 MB)

> Kurulum dosyası imzasız olduğu için Windows SmartScreen uyarı gösterebilir: **Ek bilgi → Yine de çalıştır**.

| Grup | Araçlar |
|---|---|
| Dönüştür | Video & Ses (FFmpeg, mümkünse kayıpsız kopyalama), Görsel (PNG/JPG/WEBP/ICO/BMP/TIFF/GIF) |
| İndir | Video & Ses (yt-dlp, 1000+ site), Fotoğraf & Galeri (gallery-dl), Küçük resim |
| Görsel | Arka plan kaldırma (yerel AI/ONNX + canlı önizlemeli renk anahtarı), Boyutlandır & Sıkıştır |
| Video | Kesici + kare yakalama, hedef boyuta sıkıştırma (2 geçiş), GIF oluşturucu |
| Araçlar | QR kod (Wi-Fi dahil), Hash doğrulama (MD5/SHA/BLAKE3) |

FFmpeg, yt-dlp, gallery-dl ve AI modelleri uygulamaya gömülü değildir. İlk kullanımda
**Ayarlar → Bileşenler** bölümünden tek tıkla indirilir ve `%APPDATA%\app.toolbox.desktop` altında tutulur.

## Geliştirme

```sh
npm install
npm run tauri dev       # geliştirme modu (sıcak yenileme)
npm run tauri build     # src-tauri/target/release/bundle/nsis altında kurulum dosyası
```

Testler:

```sh
cd src-tauri
cargo test                 # birim testleri
cargo test -- --ignored    # gerçek AI modeliyle uçtan uca test (u2netp, ~5 MB indirir)
```

## Yapı

- `src-tauri/src/jobs.rs`: iş kuyruğu, eşzamanlılık sınırı, ilerleme olayları, iptal
- `src-tauri/src/media.rs`: FFmpeg araçları
- `src-tauri/src/download.rs`: yt-dlp / gallery-dl / thumbnail
- `src-tauri/src/images.rs`: SIMD boyutlandırma, kodlayıcılar, renk anahtarı
- `src-tauri/src/bgremove.rs`: ONNX Runtime ile arka plan kaldırma
- `src/tools/*.svelte`: her aracın sayfası · `src/lib/tools.ts`: araç listesi
