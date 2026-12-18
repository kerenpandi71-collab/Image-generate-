# Avatar Studio — Rust Native

Generator avatar anime dan wallpaper prosedural untuk Android. **UI dan mesin gambar ditulis dengan Rust**, tanpa model AI, API key, server, atau koneksi internet.

## Implementasi

- `rust/`: mesin raster 2D, RNG deterministik, avatar, dan 5 wallpaper prosedural.
- `rust-ui/`: UI native berbasis egui/eframe, berjalan melalui Android `NativeActivity`.
- `app/`: wadah APK Android dan manifest. Tidak ada Activity Kotlin/Java khusus yang diperlukan untuk UI.
- `.github/workflows/android.yml`: menguji engine Rust, membangun native library untuk tiga ABI, lalu mengemas APK.

## Fitur pada UI Rust

- Mode Avatar dan Wallpaper.
- Pilihan karakter acak/cewek/cowok.
- Pilihan warna rambut.
- Lima wallpaper: Sunset, Ombak, Mandala, Malam Berbintang, dan Nebula.
- Seed deterministik dan tombol seed acak.
- Render gambar langsung di layar.

## Build melalui GitHub Actions

Workflow menjalankan:

1. `cargo test --manifest-path rust/Cargo.toml` untuk pengujian mesin gambar.
2. `cargo ndk` untuk membangun `libmain.so` bagi arm64-v8a, armeabi-v7a, dan x86_64.
3. Gradle mengemas library Rust ke APK melalui Android NativeActivity.
4. APK diunggah sebagai artifact bernama `AvatarStudio-Rust-debug-apk`.

## Catatan

NativeActivity adalah Activity bawaan Android. UI aplikasi berjalan dari Rust/egui, sedangkan Android tetap menyediakan lifecycle dan sistem operasi. Build APK harus dinyatakan berhasil oleh GitHub Actions sebelum APK dianggap siap dipasang.

Fitur simpan ke galeri, bagikan, dan riwayat dari UI Kotlin sebelumnya belum dipindahkan ke UI Rust pada tahap migrasi ini.
