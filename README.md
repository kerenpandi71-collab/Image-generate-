# Anime Illustration Studio — Rust Native

Generator ilustrasi anime 2D dan wallpaper prosedural untuk Android. **UI dan mesin gambar ditulis dengan Rust**, berjalan offline tanpa model AI, API key, server, atau koneksi internet.

## Implementasi

- `rust/`: mesin raster 2D, RNG deterministik, renderer portrait anime, dan 5 wallpaper prosedural.
- `rust-ui/`: UI native berbasis egui/eframe melalui Android `NativeActivity`.
- `app/`: wadah APK Android dan manifest.
- `.github/workflows/android.yml`: pengujian engine, kompilasi native library untuk tiga ABI, dan pengemasan APK.

## Fitur yang sudah tersedia

- **Anime Portrait:** komposisi portrait dengan wajah berproporsi lebih ramping, mata anime berlapis, iris/pupil/catchlight, shading kulit, highlight rambut, beberapa lapisan poni, dan busana bahu/torso.
- **Prompt tema lokal:** kata kunci seperti `sakura`, `sunset`, `cyberpunk neon`, `ocean`, `forest`, dan `night` memilih palet warna dan elemen latar secara lokal. Prompt bukan model text-to-image dan tidak dikirim ke internet.
- Pilihan karakter acak/cewek/cowok dan warna rambut.
- Lima wallpaper: Sunset, Ombak, Mandala, Malam Berbintang, dan Nebula.
- Seed deterministik untuk mengulang hasil dan tombol seed acak.
- Render 2x lalu downsample untuk garis dan kontur yang lebih halus.
- Tes otomatis untuk ukuran output, determinisme seed, dan variasi prompt.

## Build melalui GitHub Actions

Workflow menjalankan:

1. `cargo test --manifest-path rust/Cargo.toml`.
2. `cargo ndk` untuk membangun `libmain.so` untuk ABI arm64-v8a (Android ARM 64-bit).
3. Gradle mengemas library Rust ke APK melalui Android NativeActivity.
4. APK diunggah sebagai artifact `AnimeIllustrationStudio-Rust-debug-apk`.

## Batasan saat ini

Generator ini adalah ilustrasi prosedural, bukan AI diffusion seperti Stable Diffusion. Prompt hanya memilih preset visual yang didukung. Fitur simpan ke galeri, bagikan, dan riwayat gambar belum tersedia di UI Rust.
