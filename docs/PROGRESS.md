# PROGRESS.md — Posisi terakhir

Jaga tetap pendek (target ≤ 35 baris). Riwayat sesi panjang masuk ke `docs/LOG.md`.

## Status sekarang

- `origin/main` terakhir: **`370b5a5`** (v0.1.9 + perapian riset Tahap 4-5).
- Branch/PR aktif: **`feat/profile-picture`** (PR #25) — **siap merge sebagai `v0.1.10`**:
  - Foto profil asli akun Windows (D50) dengan fallback inisial (`490535d`).
  - Pin default launcher, simpan ke `pins.toml`, tombol `Pinned`/`All Apps`, reset tampilan awal (D54, `05bae1f`), dan menu klik kanan native launcher.
  - Flyout popup ringan topbar untuk Wi-Fi, suara, notifikasi, pengaturan cepat, dan profil (D51, `c21b42d`), muncul tepat di bawah topbar dengan label status info.
  - Menjalankan Mashell baru otomatis menutup instance lama lewat `Local\MashellQuit` agar appbar dilepas bersih.
- Keputusan Tahap 4 (D50–D54) sudah dicatat di `docs/DECISIONS.md`; hanya **Q14** (gaya logo) yang ditunda ke Tahap 5.

## Langkah berikutnya

1. Merge PR #25 (`feat/profile-picture`, `v0.1.10`) ke `main` (*Create a merge commit*, D49).
2. Lanjut ke Tahap 5 (ikon/logo Q14, autostart opt-in D27, sembunyikan taskbar penuh D26).

## Prompt sesi berikutnya

```text
Lanjutkan Mashell: cek `git status` dan `git log -n 5 --oneline` dulu; bila PR #25 (`feat/profile-picture`) sudah
di-merge, mulai Tahap 5 (Q14 logo, D27 autostart opt-in, D26 sembunyikan taskbar penuh). Bila belum, bantu uji
manual atau perbaiki temuan CI di branch yang sama dengan commit atomik per fitur.
Baca AGENTS.md dan docs/PROGRESS.md saja dulu. Untuk bahan riset, ikuti tabel pemicu di AGENTS.md
(jangan baca folder docs/riset/ secara penuh). Tanpa trailer atribusi.
```
