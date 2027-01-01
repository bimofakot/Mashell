# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`be003a0`** (merge PR #27: logo Q14 & perbaikan menu tray).
- Branch/PR aktif: **`chore/release-v0.1.12`** — siap commit, push, dan merge sebagai rilis **`v0.1.12`**.
- Hasil ukur `scripts/measure.ps1` (`v0.1.12` release, bar + launcher + dock + tray + SMTC):
  - **Private:** **9,4 MB** | **Working Set:** **29,9 MB** | **Handles:** 366 | **CPU:** 0,4s *(vs Seelen UI 753,2 MB; target < 80 MB).*
- `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` (43 passed), dan `cargo build --release` bersih.
- Keputusan yang masih terbuka: Tidak ada.

## Langkah berikutnya

1. Commit, push (atas izin Andra), lalu merge PR `chore/release-v0.1.12` ke `main` (*Create a merge commit*, D49) untuk memicu `release.yml` (`v0.1.12`).
2. Verifikasi pembaruan otomatis di lapangan (`0.1.11` -> `0.1.12`) setelah tag rilis terbit.

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: cek `git status` dan `git log -n 5 --oneline` dulu.
Bila `chore/release-v0.1.12` sudah di-merge, bersihkan branch lokal dan tanyakan hasil verifikasi update `v0.1.12`
serta fokus polesan berikutnya (mis. backlog multi-monitor / fitur tambahan).
Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi.
```
