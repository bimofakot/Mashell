# Tema, aksesibilitas, dan bahasa — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D20, D25, Q21, UI-SPEC · awalan A11Y

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

Tema gelap tetap (warna eksplisit) sudah konsisten. Celah terbesar: tidak ada dukungan pembaca layar, bar dan dock tidak bisa dipakai dengan keyboard, kontras tinggi diabaikan, dan bahasa antarmuka campur (Indonesia dan Inggris). Yang paling murah dikerjakan dulu: menyeragamkan bahasa.

## 2. Temuan

### 2.1 Tema

- Semua warna ditulis langsung di `.slint`. Launcher memaksa `Palette.color-scheme` gelap (D20).
- **[analisis agent]** Tema terang belum diminta. Bila kelak perlu, kumpulkan warna ke satu `global Theme` dulu. Itu juga memudahkan kontras tinggi.
- **[belum terverifikasi]** Windows 10 menyimpan pilihan mode aplikasi di nilai registri `AppsUseLightTheme`. [terkait, komunitas: https://learn.microsoft.com/en-us/answers/questions/715081/how-to-detect-windows-dark-mode]

### 2.2 Kontras tinggi

- Windows punya parameter kontras tinggi (`SPI_GETHIGHCONTRAST`, struktur `HIGHCONTRASTW`). [rujukan, isi belum dibaca: https://learn.microsoft.com/en-ie/windows/win32/winauto/high-contrast-parameter]
- **[analisis agent]** Karena warna Mashell eksplisit, kontras tinggi tidak berpengaruh sama sekali.
- **[analisis agent]** Teks abu `#8a8a8a` pada `#262626` (placeholder pencarian) dan titik dock `#8a8a8a` layak dicek rasio kontrasnya.

### 2.3 Pembaca layar dan keyboard

- `default-features = false` tanpa fitur `accessibility`; `Cargo.lock` tidak memuat `accesskit`. **[analisis agent]** jadi Narator tidak mendapat pohon UI. **[perlu uji]**
- Elemen buatan sendiri (`Pill`, `IconButton`, `DockCell`, `AppCell`) tidak punya `accessible-role`/`accessible-label`. Tombol ikon memakai glyph MDL2 yang tidak bermakna bila dibacakan.
- Launcher sudah bisa dipakai penuh untuk memilih aplikasi dengan keyboard (panah, Enter, Esc). Tombol footer dan menu power belum bisa difokus.
- Bar dan dock memakai `WS_EX_NOACTIVATE`, sehingga tidak menerima fokus keyboard. Win+angka milik taskbar Windows tidak berlaku untuk dock ini.
- **[analisis agent]** Aksesibilitas penuh menambah ukuran dan mungkin RAM saat ada klien. Ukur dulu. Changelog mencatat perbaikan kebocoran memori saat klien aksesibilitas aktif pada rilis terdahulu. [sumber: https://github.com/slint-ui/slint/blob/master/CHANGELOG.md]

### 2.4 Skala teks

- Ukuran font tetap (9 sampai 16px) dan tinggi bar/sel tetap. Skala DPI ditangani lewat `scale_factor`.
- **[perlu uji]** Setelan "perbesar teks" (terpisah dari skala layar) kemungkinan tidak diikuti.

### 2.5 Bahasa

- Campur sekarang: "Apps Menu", "Applications", "All Apps", nama hari/bulan Inggris (`main.rs`) vs "Ketik untuk mencari", "Kunci", "Matikan", "Update ...: mulai ulang".
- Slint: teks dibungkus `@tr()`, terjemahan `.po` dibundel lewat `with_bundled_translations` di `build.rs`, bahasa dipilih otomatis dari locale (dengan `std`) atau lewat `slint::select_bundled_translation`. [sumber: https://docs.slint.dev/latest/docs/slint/guide/development/translations/]
- `@tr()` tidak mencakup string dari Rust (hari, bulan, pil pembaruan).
- **[analisis agent]** Untuk sekarang pilih satu bahasa dan tulis langsung. Infrastruktur terjemahan baru perlu bila ada pengguna selain Andra atau ada Pengaturan bahasa (Q21).

## 3. Daftar periksa

- [ ] [A11Y-001] P2 | ada | Tema gelap konsisten, tidak ikut mode terang Windows
- [ ] [A11Y-002] P2 | belum | Seragamkan bahasa antarmuka (tanya Andra: Indonesia atau Inggris)
- [ ] [A11Y-003] P2 | sebagian | Navigasi keyboard launcher, termasuk footer dan menu power
- [ ] [A11Y-004] P3 | belum | Cek kontras teks dan titik abu-abu
- [ ] [A11Y-005] P3 | belum | `accessible-role`/`label` pada tombol, lalu uji fitur `accessibility` dan ukur RAM
- [ ] [A11Y-006] P3 | belum | Deteksi kontras tinggi dan pakai warna sistem
- [ ] [A11Y-007] P3 | belum | Uji Narator, perbesar teks, dan DPI 150%
- [ ] [A11Y-008] X | belum | Tema terang dan sistem tema kustom
- [ ] [A11Y-009] X | belum | Terjemahan `.po` multibahasa sebelum ada kebutuhan

## 4. Sumber

- https://docs.slint.dev/latest/docs/slint/guide/development/translations/
- https://github.com/slint-ui/slint/blob/master/CHANGELOG.md
- https://learn.microsoft.com/en-ie/windows/win32/winauto/high-contrast-parameter (hanya dari hasil pencarian)
- https://learn.microsoft.com/en-us/answers/questions/715081/how-to-detect-windows-dark-mode (hanya dari hasil pencarian)
- Kode proyek: `ui/*.slint`, `src/main.rs`, `src/win/window.rs`, `Cargo.toml`, `Cargo.lock`
