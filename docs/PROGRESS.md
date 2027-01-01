# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`92815b4`** (`v0.1.11` merge PR #26).
- Branch/PR aktif: **`build/skrip-ikon`** (target `v0.1.12`):
  - Tambah `scripts/buat-ikon.ps1` untuk membuat `assets/mashell.ico` multi-ukuran dari `.svg`/`.png`/`.jpg`/dll. dengan cadangan `.old`, `.old.2`, dst.
- Rilis `v0.1.11` selesai:
  - Ketahanan appbar & DPI (`TaskbarCreated`, `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `PBT_APMRESUMEAUTOMATIC`, D37).
  - Widget musik SMTC (D13), tema warna live (`dark`/`light`/`midnight`/`ocean`), animasi `120ms`, Pengaturan lengkap (D52).
  - Autostart opt-in (D27), system tray minimal (D51), sembunyikan taskbar penuh (D26), lepas tombol `×` topbar.
  - Cek update per jam + retry cepat + tombol manual (D41), VersionInfo Windows + `.ico` awal (D29).
- `cargo fmt`, `cargo clippy --all-targets`, `cargo test` (43 passed), dan `cargo build` bersih.
- Keputusan yang masih terbuka: **Q14** (gaya logo final — `assets/logo-1-shell.svg`, `logo-2-monogram.svg`, atau `logo-3-layers.svg`).

## Langkah berikutnya

1. Diskusikan dan putuskan pilihan gaya logo Mashell (**Q14**); bila perlu ubah ikon pakai `pwsh scripts/buat-ikon.ps1`.
2. Lanjutkan di branch `build/skrip-ikon` dengan commit atomik per fitur untuk target `v0.1.12`, atau merge setelah siap.
3. Verifikasi alur pembaruan otomatis (dari `0.1.11` ke `0.1.12`) dan lakukan audit RAM (`scripts/measure.ps1`).

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: cek `git status` dan `git log -n 5 --oneline` dulu. Rilis `v0.1.11` sudah di-merge ke `main`.
Tanyakan kepada Andra prioritas berikutnya: keputusan logo Q14 (lihat usulan di assets/), uji pembaruan,
atau fitur/polesan tertentu. Bila membuat perubahan kode, buat branch fitur baru dengan commit atomik per fitur.
Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi.
```
