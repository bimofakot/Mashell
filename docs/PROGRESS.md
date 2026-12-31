# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`d1e37b6`** (`v0.1.10` + perapian README).
- Branch/PR aktif: **`feat/tahap-4-5`** — **siap commit, push, dan merge sebagai `v0.1.11`**:
  - Perbaikan cek pembaruan (cek tiap 1 jam, retry cepat saat error, `no-cache`, dan tombol cek manual di Pengaturan).
  - Metadata Windows Properties (`VersionInfo`) & ikon `.ico` multi-ukuran lewat `winresource` (D29); 3 usulan SVG ada di `assets/`.
  - Tahap 3e: ketahanan appbar & DPI (`TaskbarCreated`, `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `PBT_APMRESUMEAUTOMATIC`, D37).
  - Tahap 4 lanjutan: widget musik SMTC (D13), tema warna global live (`dark`/`light`/`midnight`/`ocean`), animasi `120ms`, Pengaturan lengkap (D52).
  - Tahap 5 awal: autostart opt-in (D27), system tray minimal (D51), sembunyikan taskbar penuh (D26), lepas tombol `×` topbar.
- `cargo fmt`, `cargo clippy --all-targets`, `cargo test` (43 passed), dan `cargo build` bersih.
- Keputusan yang masih terbuka: **Q14** (gaya logo final — `assets/logo-1-shell.svg`, `logo-2-monogram.svg`, atau `logo-3-layers.svg`).

## Langkah berikutnya

1. Commit atomik di branch `feat/tahap-4-5`, push (atas izin Andra), lalu merge PR `v0.1.11` ke `main` (*Create a merge commit*, D49).
2. Sesi berikutnya: diskusikan dan putuskan perbaikan lanjutan dari hasil uji `v0.1.11` serta gaya logo (Q14).

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: cek `git status` dan `git log -n 5 --oneline` dulu; bila PR `feat/tahap-4-5` (`v0.1.11`) sudah
di-merge, tanyakan dulu daftar perbaikan/fitur lanjutan yang ingin diputuskan bersama (termasuk Q14 logo di assets/).
Bila belum di-merge, bantu uji manual atau perbaiki temuan CI di branch yang sama dengan commit atomik per fitur.
Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi.
```
