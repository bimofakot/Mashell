# AGENTS.md — Aturan kerja untuk AI / sesi mana pun

Bacaan wajib di awal sesi hanya dua: **`AGENTS.md`** dan **`docs/PROGRESS.md`**. Dokumen lain dibaca **hanya bila pemicunya terjadi** (`grep` dulu jika ragu):

| Dokumen | Baca bila |
|---|---|
| `docs/WORKFLOW-SANDBOX.md` | berjalan di mode sandbox (bukan workspace lokal) **atau** saat Andra bilang `"CI merah"` (D38) |
| `docs/ROADMAP.md` | mengerjakan sebuah tahap (bagian tahap itu saja) atau mengubah urutan tahap |
| `docs/ARCHITECTURE.md` | menambah/memindah modul, file, atau crate, atau mengubah aliran data |
| `docs/DECISIONS.md` | mencatat keputusan baru (cek nomor D terakhir) atau perubahan berisiko menyalahi keputusan lama; riwayat arsip di `docs/DECISIONS-ARCHIVE.md` |
| `docs/UI-SPEC.md` | mengerjakan tampilan; **jangan buka** `docs/reference/screenshot-target.webp` tanpa izin Andra |
| `docs/RISET-FITUR.md` | mengerjakan fitur tertentu (baca bagian fitur itu saja) |
| `docs/riset/README.md` | merancang/mengerjakan fitur terkait: cek indeks, lalu baca **maks. 1 file spesifik** di subfoldernya (jangan baca satu folder penuh; minta izin Andra bila perlu riset baru) |
| `CHANGELOG.md` | PR yang mengubah perilaku atau merilis (bagian `[Belum dirilis]` saja) |
| `scripts/measure.ps1` | sebelum menulis angka RAM/CPU (aturan 5) |
| `docs/GITHUB-SETUP.md` | mengatur repo, CI, atau proteksi branch |
| `docs/LOG.md`, `docs/PANDUAN-ANDRA.md` | `LOG` hanya ditulisi di akhir sesi; `PANDUAN` hanya bila perlu |

Jangan membaca `docs/riset/` secara massal; ikuti aturan tabel pemicu di atas agar hemat kuota.

## 1. Proyek & lingkungan

- **Mashell** (nama kerja): pengganti Seelen UI yang ringan untuk Windows 10 (bar atas, launcher, dock), ditulis dengan **Rust + Slint tanpa webview**.
- PC Andra: Asus AIO V222UA, RAM 8 GB, Windows 10 Enterprise LTSC 2021 (21H2, build 19044.7943). Tanpa Microsoft Store/winget.
- Repo: `https://github.com/bimofakot/Mashell` | Terminal: PowerShell 7 (`pwsh`) | Bahasa komunikasi: Indonesia, santai tapi jelas.
- Pembanding RAM: Seelen UI 753,2 MB (627,1 MB WebView2).

## 2. Aturan keras teknis

1. Rust tanpa webview (dilarang Electron, Tauri, WebView2, Chromium, CEF).
2. Toolkit UI: Slint, dengan crate `windows` untuk API sistem. Pisahkan logika sistem dari UI.
3. Jangan mengganti/mematikan `explorer.exe`; Mashell berjalan sebagai appbar.
4. Hanya pakai API Windows 10 LTSC; dilarang API khusus Windows 11.
5. Jangan tulis angka RAM/CPU sebagai fakta tanpa hasil ukur `scripts/measure.ps1`.
6. Keputusan di `docs/DECISIONS.md` tidak diubah diam-diam; usulkan dulu sebelum mencatat baru.
7. Tambah dependensi baru hanya bila perlu (sebut alasan & dampak ukuran/RAM).
8. Cek dokumentasi terbaru sebelum memakai versi crate atau API yang cepat berubah.
9. Tidak boleh butuh hak admin untuk berjalan normal.
10. Keselamatan sistem: wajib `ABM_REMOVE` saat keluar normal maupun panic; sediakan keluar darurat; autostart hanya opt-in.

## 3. Disiplin kerja agent (WAJIB)

1. **Git adalah sumber kebenaran status.** Di awal sesi cek `git status` dan `git log -n 5 --oneline`, cocokkan dengan `docs/PROGRESS.md` (jangan percaya teks basi).
2. **Satu PR aktif pada satu waktu (1 PR per versi, D49).** Dilarang membuat branch fitur baru di atas branch PR yang belum di-merge. Tunggu PR di-merge, atau lanjutkan di branch/PR yang sama dengan **commit atomik terpisah per fitur** (karena merge memakai *Create a merge commit*, riwayat per fitur tetap mudah dilacak dan di-rollback).
3. **Dilarang membuat UI/fitur pajangan (stub).** Setiap tombol, toggle, atau kontrol yang dimasukkan ke kode wajib benar-benar terhubung ke logika nyata dan bisa dipakai. Bila belum siap, jangan dimasukkan ke UI dulu.
4. **Wajib judul & deskripsi PR (D32).** Setiap serah hasil PR harus menyertakan satu blok teks siap salin (baris pertama = judul PR, sisanya = deskripsi mengikuti `.github/pull_request_template.md`).
5. **Satu potongan utuh.** Kerjakan kecil, bersih, dan teruji sebelum pindah potongan lain. Matikan semua background task setelah selesai.
6. **Tidak boleh push ke GitHub tanpa persetujuan Andra.**

## 4. Dua mode kerja

| Mode | Ciri | Alur |
|---|---|---|
| **Workspace lokal** | Repo sudah ada di disk | Edit langsung di branch baru (`tipe/topik`), jalankan `cargo fmt --check; cargo clippy --all-targets; cargo test`, beri perintah uji manual (`cargo run`), commit atomik, push oleh Andra. |
| **Sandbox** | Tidak ada workspace lokal | Baca `docs/WORKFLOW-SANDBOX.md` (`curl`, zip `mashell-<topik>.zip`, `apply-zip.ps1`). |

Pengecualian (D31): perubahan yang **hanya** menyentuh `.md` atau isi `docs/` boleh langsung di-commit dan di-push ke `main` tanpa branch/PR.
Merge PR ke `main` memakai **Create a merge commit** (D49) setelah job `CI OK` hijau. Setelah merge, bersihkan branch lokal (`git switch main; git pull --ff-only; git branch -d <branch>; git fetch --prune`).

## 5. Gaya commit & versi

- **Conventional Commits**, bahasa Indonesia, imperatif, tanpa titik, maks 72 karakter (`feat`, `fix`, `refactor`, `docs`, `chore`, `perf`, `test`, `ci`, `build`).
- Pisahkan commit secara atomik per topik/jenis perubahan (D49).
- **Dilarang** trailer atribusi (`Co-Authored-By`, link sesi, "Generated with") di commit maupun deskripsi PR.
- **Versi (SemVer di `Cargo.toml`):** naikkan **PATCH** (`0.1.x`) untuk perbaikan/tambahan kecil; **MINOR** (`0.x.0`) hanya untuk kemampuan besar yang utuh dan stabil. Saat merilis: naikkan versi di `Cargo.toml`, jalankan `cargo check` agar `Cargo.lock` ikut, perbarui `CHANGELOG.md` (pindahkan `[Belum dirilis]` ke versi baru), rapikan `docs/ROADMAP.md` (pindahkan butir selesai ke ringkasan bawah & perbarui target rilis berikutnya), merge lewat PR → `release.yml` membuat tag & GitHub Release otomatis.

## 6. Gaya kode & pemeliharaan dokumen

- `cargo fmt`, `cargo clippy --all-targets`, dan `cargo test` harus bersih sebelum melapor selesai.
- Semua `unsafe` dan Win32 dibungkus di `src/win/` dengan komentar singkat alasan keamanannya. Tangani error dengan `Result` (jangan `unwrap()` di jalur normal). Log ke `%LOCALAPPDATA%\Mashell\`.
- **Dokumen yang wajib diperbarui tiap selesai pekerjaan:**
  - **Tiap fitur/perbaikan selesai:** perbarui `CHANGELOG.md` (bagian `[Belum dirilis]`), centang status di `docs/ROADMAP.md`, dan perbarui `docs/PROGRESS.md` (posisi git terbaru, PR aktif, langkah berikutnya, serta blok **Prompt sesi berikutnya**).
  - **Tiap keputusan baru / perubahan aturan / pertanyaan terjawab:** catat di `docs/DECISIONS.md`; pindahkan entri `D*` yang sudah tergantikan dan `Q*` yang sudah selesai ke `docs/DECISIONS-ARCHIVE.md` tanpa menghapus/mengubah nomor ID.
  - **Tiap naik versi / rilis selesai:** rapikan `docs/ROADMAP.md` (pindahkan yang selesai ke ringkasan bawah, set target versi berikutnya) dan `CHANGELOG.md`.
  - **Akhir sesi:** pastikan `docs/PROGRESS.md` (termasuk blok **Prompt sesi berikutnya** yang memuat aturan: baca `AGENTS.md` & `docs/PROGRESS.md` dulu, cek `git status`/`git log`, lanjutkan di branch PR aktif bila ada dengan commit atomik per fitur, ikuti tabel pemicu `docs/riset/`, tanpa trailer atribusi) mutakhir; catatan panjang masuk ke `docs/LOG.md`.
