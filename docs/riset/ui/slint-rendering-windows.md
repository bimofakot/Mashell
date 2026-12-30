# Slint dan rendering di Windows — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D3, D6, D16, D20 · awalan SLINT

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

Versi stabil terbaru Slint adalah 1.19.1 (24 Nov 2026), sama dengan yang terkunci di `Cargo.lock`. Tidak perlu upgrade. Pilihan renderer `software` (D16) masih tepat. Batasannya perlu diingat sebelum mendesain efek visual: tanpa rotasi/skala, tanpa `inner-shadow`, dan teks hanya untuk aksara Barat.

## 2. Temuan

### 2.1 Versi

- 1.19.1 terbaru, 1.19.0 rilis 16 Nov 2026. [sumber: https://crates.io/crates/slint]
- 1.19.0: pencarian font sistem pindah ke latar (startup lebih cepat), font default Windows diperbaiki, animasi mengikuti setelan kurangi gerak di Windows, jendela Windows tidak lagi digambar terus saat jendela lain beranimasi. [sumber: https://github.com/slint-ui/slint/blob/master/CHANGELOG.md]
- 1.19.1: perbaikan panic renderer software pada `Clip` bersudut bulat yang jauh di luar layar, dan panic winit saat skala layar berubah setelah `set_size()` fisik. [sumber: changelog di atas]
- Versi sebelumnya juga memuat perbaikan repaint parsial renderer software setelah skala berubah (#13568). [sumber: changelog di atas]

### 2.2 Renderer software

- Murni CPU, ringan, mendukung render parsial. [sumber: https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/]
- Belum ada: rotasi dan skala, properti `inner-shadow-*`, garis tepi teks pada font bitmap/tertanam. Teks terbatas aksara Barat. [sumber: halaman yang sama]
- **[analisis agent]** Efek "membesar saat hover" gaya macOS jangan memakai transform. Ubah `width`/`height` `Image` bila perlu.
- **[perlu uji]** Nama aplikasi beraksara CJK/Arab di launcher dan dock bisa tampil salah.
- **[belum terverifikasi]** Kualitas `drop-shadow` di renderer software. Coba dulu sebelum mengandalkannya.
- `SLINT_BACKEND=winit-software` memaksa renderer. Karena hanya fitur `renderer-software` yang dikompilasi, Mashell tidak perlu ini. [sumber: https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_winit/] **[analisis agent]** untuk bagian kedua.

### 2.3 Kondisi proyek

- `Cargo.toml`: `default-features = false` dengan `std`, `compat-1-2`, `backend-winit`, `renderer-software`, `raw-window-handle-06`.
- Jendela `no-frame`, `always-on-top`, latar `transparent`. Gaya tool window dipasang lewat Win32 (`src/win/window.rs`) dan harus dipasang ulang tiap jendela ditampilkan karena winit menimpanya.
- HWND baru ada setelah event loop jalan, sehingga `main.rs` mencoba tiap 30 ms sampai ketemu.
- Launcher memakai `Flickable` + `for` untuk seluruh aplikasi: semua sel dibuat sekaligus.
- **[analisis agent]** `ListView` hanya memvirtualkan daftar satu kolom. Untuk grid, virtualisasi per baris (7 ikon per baris) mungkin bisa, tetapi kerjakan hanya bila pengukuran menunjukkan masalah.
- `app.slint` belum memakai `slint-project.json`/edition. Tidak wajib. [sumber: changelog 1.19.0]

### 2.4 Transparansi

- **[perlu uji]** Transparansi dan sudut bulat renderer software di LTSC 21H2 (syarat D16). Dokumentasi backend winit yang dibaca tidak membahas transparansi.
- **[belum terverifikasi]** Blur/acrylic di balik jendela tidak disediakan Slint, dan API resminya di Windows 10 terbatas. Pakai warna semi-transparan seperti sekarang (`#1a1a1ad9` di dock).

## 3. Daftar periksa

- [ ] [SLINT-001] P1 | ada | Memakai Slint stabil terbaru (1.19.1)
- [ ] [SLINT-002] P1 | ada | Renderer software saja, tanpa GPU dan tanpa webview
- [ ] [SLINT-003] P1 | sebagian | Transparansi dan sudut bulat terbukti benar di LTSC (catat hasil uji)
- [ ] [SLINT-004] P2 | ada | Gaya tool window dipasang ulang setiap jendela tampil
- [ ] [SLINT-005] P2 | belum | Uji ganti skala DPI (100/125/150%) pada bar, dock, launcher
- [ ] [SLINT-006] P2 | belum | Uji nama aplikasi beraksara non-Latin
- [ ] [SLINT-007] P3 | belum | Virtualisasi grid launcher bila aplikasi banyak dan terbukti lambat
- [ ] [SLINT-008] P3 | belum | Aturan desain: hindari rotasi, skala, `inner-shadow`
- [ ] [SLINT-009] X | belum | Pindah ke femtovg/Skia demi efek (RAM naik, lihat D16)

## 4. Sumber

- https://crates.io/crates/slint
- https://github.com/slint-ui/slint/blob/master/CHANGELOG.md
- https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/
- https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_winit/
- Kode proyek: `Cargo.toml`, `Cargo.lock`, `ui/*.slint`, `src/main.rs`, `src/win/window.rs`
