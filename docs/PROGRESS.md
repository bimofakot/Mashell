# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.8** sedang disiapkan di branch `fix/v017-bugs` (PR menunggu CI & merge): memperbaiki bug uji 0.1.7 (topbar fullscreen, topbar turun setelah kill paksa, dock auto-hide area pemicu & hysteresis 600 ms, ikon Wi-Fi akurat 0–3 bar).
- Versi **0.1.7** sudah di-merge ke `main` (PR #20, `d2bac42`): memuat Tahap 3c (D45/Q17), 3d (D47/Q19), dan 3e (D48/Q20). PR #21 (`057184d`, D49) juga sudah di-merge.
- **Semua pertanyaan Tahap 4 sudah dijawab (30 Des 2026):** Q7 (D50), Q15 (D51), Q18 (selesai di PR #19), Q21 (D52), Q22 (D53), Q23 (D54). Hanya **Q14** (gaya logo) yang sengaja ditunda ke Tahap 5.
- `docs/reference/screenshot-target.png` (2,2 MB) sudah dikompres menjadi `docs/reference/screenshot-target.webp` (56 KB) dan hanya dibuka dengan izin Andra.
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux (target Windows tidak bisa dipasang), jadi kode Win32 baru teruji lewat build Andra dan CI.

- **Alur kerja (29 Des 2026):** sinkronisasi GitHub di project knowledge tidak dipakai lagi (boros limit). Sesi baru mengambil file yang dibutuhkan lewat `curl` dari raw GitHub; `git clone --depth 1` hanya untuk build/uji kode dan setelah izin Andra.
- **Dokumen disesuaikan (29 Des 2026):** AGENTS.md (tabel pemicu baca, alur curl) dan PANDUAN-ANDRA.md (teks instruksi Project baru, langkah sync dihapus) sudah diperbarui. Andra menempel instruksi baru ke Project di claude.ai.
- **Riset (keputusan Andra, 29 Des 2026):** `docs/riset/` (13 file + indeks, hasil riset 28 Des) **diabaikan dulu**: jangan dibaca kecuali Andra memintanya, karena terlalu boros limit dan membuat pengerjaan tidak maju. Rujukan fitur yang dipakai sekarang: `docs/RISET-FITUR.md` (bagian yang relevan saja). Riset lanjutan nanti: satu file per sesi, setelah Andra memberi izin.
- **CI lapor ke PR (29 Des 2026, D38):** `lapor-pr` di `ci.yml` + `scripts/ci/komentar.py`, disiapkan di branch `ci/laporan-pr`, menunggu Andra menerapkan, push, dan memastikan komentar muncul di PR (uji nyata: sengaja buat satu langkah merah). Tata cara "CI merah": AGENTS.md bagian 4b.

## Langkah berikutnya

Sekarang Tahap 3b (Tahap 3.5 selesai, D39 sampai D43).

3. PR `fix/dock-v015-bugs` (0.1.6) sudah di-merge (`fd1b99b`).
4. PR #17 `feat/debug-aumid` (spike `--debug-windows` cetak AUMID untuk Q18) sudah di-merge ke `main` (`d532298`).
5. PR #18 `ci/streamline-workflow` (D44) sudah di-merge ke `main` (`ef504e1`).
6. PR #19 `feat/split-pwa-aumid` (Tahap 3b butir 4 / Q18) sudah di-merge ke `main` (`51f8c22`).
7. PR #20 `feat/dock-context-menu-pins` (**0.1.7**) sudah di-merge ke `main` (`d2bac42`) dengan *Create a merge commit*: memuat Tahap 3c (D45/Q17), 3d (D47/Q19), dan 3e (D48/Q20).
8. PR #21 `ci/merge-commit-and-report` (D49) sudah di-merge ke `main` (`057184d`).
9. **Sedang berjalan (0.1.8, branch `fix/v017-bugs`):** perbaikan bug uji 0.1.7 sudah lulus uji lokal, versi dinaikkan ke 0.1.8, siap push & PR. Setelah di-merge, lanjut **Tahap 4** (D50–D54: identitas/foto profil, GUI Pengaturan *lazy*, menu profil, pin default launcher, tray minimal & flyout topbar).

## Pengukuran yang sudah ada

| Hal | Hasil | Sumber |
|---|---|---|
| Seelen UI (proses utama + 8 proses WebView2 miliknya) | 753,2 MB total, 627,1 MB dari WebView2, CPU 0% idle | Skrip `top` milik Andra, 24 Des 2026 |
| Mashell Tahap 2 putaran 2 (cache ikon via proses anak): sebelum / terbuka / setelah 10x buka-tutup | Private 11,10 / 11,20 / 11,30 MB, Working Set 26,60 / 30,70 / 31,00 MB, 311 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 2 putaran 1 (launcher, pindai ikon di proses utama), setelah dibuka | Private 40,10 MB, Working Set 57,30 MB, 425 handle, CPU 10,2 s | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 1, bar atas berjalan (build rilis) | Private 3,40 MB, Working Set 15,20 MB, 226 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 0, jendela uji 360x120, renderer software | Private 3,8 MB, Working Set 16,0 MB, 221 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 0, renderer femtovg (dibuang) | Private 31,8 MB, Working Set 59,2 MB, 357 handle | idem |

## Prompt sesi berikutnya

Perbarui blok ini di akhir SETIAP sesi (dan tampilkan juga di balasan terakhir). Tempel utuh sebagai pesan pertama di chat baru.

```text
Lanjutkan Mashell: PR #20 (0.1.7, d2bac42) dan PR #21 (D49, 057184d) sudah di-merge ke main.
Semua keputusan Q7/Q15/Q18/Q21/Q22/Q23 sudah dicatat di DECISIONS.md (D50–D54); Q14 ditunda ke Tahap 5.
screenshot-target.png sudah dikompres ke screenshot-target.webp (56 KB, jangan dibuka tanpa izin Andra).
Tugas berikutnya: perbaiki bug uji 0.1.7 yang tercatat di ROADMAP.md (topbar fullscreen, dock smart auto-hide
area pemicu & terlalu agresif saat memilih ikon, ikon Wi-Fi selalu penuh). Setelah beres, lanjut ke Tahap 4
(D50–D54). JANGAN baca docs/riset/. Baca AGENTS.md dan docs/PROGRESS.md dulu, ikuti alur kerja lokal di AGENTS.md §4a.
Matikan semua background task setelah selesai. "CI merah": AGENTS.md bagian 4b. Tanpa trailer atribusi AI.
```
