# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`cdb787d`** (sinkronisasi dokumen pasca-merge `v0.1.11`).
- Branch/PR aktif: **`feat/v0.1.12`** — finalisasi logo `logo-3-layers.svg` (`assets/mashell.ico` & `assets/mashell-64.png`, ikon jendela & UI) + perbaikan chevron & posisi menu system tray.
- Rilis `v0.1.11` selesai:
  - Ketahanan appbar & DPI (`TaskbarCreated`, `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `PBT_APMRESUMEAUTOMATIC`, D37).
  - Widget musik SMTC (D13), tema warna live (`dark`/`light`/`midnight`/`ocean`), animasi `120ms`, Pengaturan lengkap (D52).
  - Autostart opt-in (D27), system tray minimal (D51), sembunyikan taskbar penuh (D26), lepas tombol `×` topbar.
  - Cek update per jam + retry cepat + tombol manual (D41), VersionInfo Windows + `.ico` awal (D29).
- `cargo fmt`, `cargo clippy --all-targets`, `cargo test` (43 passed), dan `cargo build` bersih.
- Keputusan yang masih terbuka: Tidak ada (Q14 selesai: `assets/logo-3-layers.svg`).

## Langkah berikutnya

1. Uji manual `cargo run` untuk memastikan ikon tampil di Pengaturan Mashell, `Apps Menu`, dan menu tray muncul di bawah topbar.
2. Audit RAM (`scripts/measure.ps1`) dan verifikasi alur pembaruan otomatis (`0.1.11` -> `0.1.12`) saat rilis `v0.1.12` terbit.

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: cek `git status` dan `git log -n 5 --oneline` dulu.
Lanjutkan di branch `feat/v0.1.12` bila belum di-merge (dengan commit atomik per fitur), atau buat branch baru
jika sudah di-merge. Prioritas berikutnya: audit RAM (`scripts/measure.ps1`) dan rilis `v0.1.12`.
Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi.
```
