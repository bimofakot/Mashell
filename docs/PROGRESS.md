# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`b1425e2`** (PR #24, **v0.1.9**) — menu profil topbar (D53), GUI Pengaturan interaktif *lazy* + hide (D52), fallback nama PC (D50), plus perbaikan PR #23 (desktop fullscreen, ambang Wi-Fi, ikon volume dinamis via COM).
- Tidak ada PR aktif. Semua branch fitur sudah dibersihkan.
- Keputusan Tahap 4 (D50–D54) sudah dicatat di `docs/DECISIONS.md`; hanya **Q14** (gaya logo) yang ditunda ke Tahap 5.
- `docs/riset/` sudah dirapikan per subfolder (≤ 118 baris/file): baca hanya lewat pemicu di `AGENTS.md` (maks. 1 file spesifik bila relevan). `docs/reference/screenshot-target.webp` jangan dibuka tanpa izin Andra.

## Langkah berikutnya

Lanjutkan sisa Tahap 4 (satu potongan utuh per PR):
1. **D50:** foto profil asli akun Windows (fallback inisial).
2. **D54:** tampilan awal launcher selalu kembali ke pin + daftar pin default aplikasi umum.
3. **D51:** system tray minimal & flyout topbar ringan (suara, Wi-Fi, notifikasi, pengaturan cepat).

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: main terakhir di b1425e2 (v0.1.9, PR #24 sudah di-merge, tidak ada PR aktif).
Lanjutkan sisa Tahap 4 (foto profil D50, pin default launcher D54, atau tray minimal & flyout D51 —
satu potongan utuh per PR). Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi AI.
```
