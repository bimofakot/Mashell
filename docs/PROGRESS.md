# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`370b5a5`** (v0.1.9 + perapian riset Tahap 4-5).
- Branch/PR aktif: **`feat/profile-picture`** (siap PR & uji manual) — foto profil asli akun Windows (D50) di topbar dan launcher dengan fallback inisial.
- Keputusan Tahap 4 (D50–D54) sudah dicatat di `docs/DECISIONS.md`; hanya **Q14** (gaya logo) yang ditunda ke Tahap 5.
- `docs/riset/` sudah dirapikan per subfolder (≤ 118 baris/file): baca hanya lewat pemicu di `AGENTS.md` (maks. 1 file spesifik bila relevan). `docs/reference/screenshot-target.webp` jangan dibuka tanpa izin Andra.

## Langkah berikutnya

Lanjutkan sisa Tahap 4 (satu potongan utuh per PR):
1. **D54:** tampilan awal launcher selalu kembali ke pin + daftar pin default aplikasi umum.
2. **D51:** system tray minimal & flyout topbar ringan (suara, Wi-Fi, notifikasi, pengaturan cepat).

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: lanjutkan sisa Tahap 4 (pin default launcher D54, atau tray minimal & flyout D51 —
satu potongan utuh per PR). Cek `git status` dan `git log -n 5 --oneline` dulu; pastikan PR `feat/profile-picture`
sudah di-merge sebelum membuat branch baru. Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset,
ikuti tabel pemicu di AGENTS.md (jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi AI.
```
