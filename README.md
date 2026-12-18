# 🎨 Avatar Studio

Aplikasi **Android native** untuk menggambar avatar anime & wallpaper — **engine rendering ditulis 100% di Rust**, UI-nya Kotlin, dibangun otomatis oleh **GitHub Actions**.

> Tanpa AI, tanpa server, tanpa API key. Semua gambar dihasilkan murni dari matematika (noise prosedural + rasterisator 2D yang ditulis sendiri di Rust).

## Fitur

| | |
|---|---|
| 👩👦 **Avatar anime** | cewek/cowok: 9 gaya rambut, 5 gaya mata (termasuk wink & sparkle), outfit (hoodie, seragam, gaun, jaket, kaos), aksesori (kacamata, jepit rambut, telinga kucing) |
| 🖼️ **5 wallpaper prosedural** | Sunset, Ombak, Mandala, Malam Berbintang, Nebula (fBm noise + domain warping) |
| 🔒 **Seed deterministik** | angka yang sama = gambar yang sama, bisa dibagikan/diulang |
| 🎨 **Pemilih warna rambut** | 14 warna + acak |
| 💾 **Simpan ke galeri** | tersimpan di `Pictures/AvatarStudio` |
| 📤 **Bagikan** | langsung ke WhatsApp/IG/dll |
| 🕘 **Riwayat** | thumbnail 24 gambar terakhir (ketuk = bagikan, tahan = hapus) |
| ⚡ **Cepat & hemat baterai** | rendering perangkat lunak di Rust + supersampling 2x untuk antialias |

## Struktur

```
rust/                    Engine rendering (Rust → libengine.so via cargo-ndk)
  src/lib.rs             Canvas 2D software rasterizer, RNG (splitmix64), value noise + fBm
  src/avatar.rs          Renderer avatar chibi
  src/wallpapers.rs      5 renderer wallpaper prosedural
  src/jni.rs             JNI bridge → dipanggil dari Kotlin
app/                     Aplikasi Android (Kotlin)
  src/main/java/...      UI + simpan galeri + share + riwayat
.github/workflows/       CI: build Rust untuk 3 arsitektur → Gradle → APK
index.html               (bonus) versi web sederhana, aktifkan GitHub Pages
```

## Build

Butuh Rust + Android NDK + JDK 17. Cukup push — GitHub Actions akan:

1. `cargo ndk` build `libengine.so` untuk `arm64-v8a`, `armeabi-v7a`, `x86_64`
2. `./gradlew assembleDebug`
3. Upload **APK** sebagai artifact + release

## Install di HP

1. Buka halaman **Actions** repo → pilih run terbaru → download **AvatarStudio-debug-apk**
2. Buka APK-nya di HP → izinkan "install dari sumber tidak dikenal" → install
3. Atau dari halaman **Releases** bila tersedia

Minimal Android 10 (API 29).
