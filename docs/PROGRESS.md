# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`370b5a5`** (v0.1.9 + perapian riset Tahap 4-5).
- Branch/PR aktif: **`feat/profile-picture`** (siap push/PR & uji manual) — foto profil asli akun Windows (D50) di topbar dan launcher dengan fallback inisial, serta perapian `README.md`, `AGENTS.md`, `ROADMAP.md`, dan arsip `DECISIONS.md` (`DECISIONS-ARCHIVE.md`).
- Keputusan Tahap 4 (D50–D54) sudah dicatat di `docs/DECISIONS.md`; hanya **Q14** (gaya logo) yang ditunda ke Tahap 5.

## Langkah berikutnya

Lanjutkan sisa Tahap 4 untuk target `v0.1.10` di branch/PR yang sama (commit atomik terpisah per fitur, D49):
1. **D54:** tampilan awal launcher selalu kembali ke pin + daftar pin default aplikasi umum + pin ke `pins.toml`.
2. **D51:** system tray minimal & flyout topbar ringan (suara, Wi-Fi, notifikasi, pengaturan cepat).

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: lanjutkan sisa Tahap 4 (pin default launcher D54, dan tray minimal & flyout D51).
Cek `git status` dan `git log -n 5 --oneline` dulu; bila PR #25 (`feat/profile-picture`) masih aktif, lanjutkan
di branch yang sama dengan commit atomik terpisah per fitur (jangan buat branch baru di atas PR yang belum di-merge).
Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi.
```
