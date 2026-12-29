# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.6** sudah rilis. **Tahap 3.5 (installer, uninstaller, pembaruan) selesai** dan lulus uji Andra 29 Des 2026:
  pasang ulang dan uninstall saat Mashell aktif tidak menyisakan ruang appbar; pembaruan versi terpasang (0.1.3 lokal ke 0.1.4) mulus.
- **Tahap 3 (dock) selesai secara fungsi.** Temuan uji dan permintaan fitur Andra dicatat di `ROADMAP.md` (Tahap 3b sampai 3e, 4, 5),
  `DECISIONS.md` (D36, D37, Q17 sampai Q24), dan riset di `RISET-FITUR.md`.
- Terbuka: Q14 (gaya logo), Q15 (taskbar vs tray), Q21 sampai Q23 (rancangan Tahap 4). Q17, Q18, Q19, Q20, dan Q24 sampai Q26 sudah dijawab (D40 sampai D48).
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
8. Branch `ci/merge-commit-and-report` (D49): pembaruan aturan *Create a merge commit* sebagai bawaan (commit atomik per topik) dan `scripts/ci/komentar.py` agar selalu menulis komentar status CI merah/hijau di PR. Menunggu push, PR, dan merge.
9. Lanjut ke Tahap 4 (Q21 sampai Q23: pengaturan GUI, menu profil, launcher).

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
Lanjutkan Mashell: PR #20 (0.1.7, Tahap 3c/3d/3e) sudah di-merge ke main (d2bac42).
Perubahan D49 (aturan Create a merge commit & scripts/ci/komentar.py selalu berkomentar status CI merah/hijau)
disiapkan di branch ci/merge-commit-and-report; cek status PR/merge-nya terlebih dahulu.
Setelah itu lanjut ke Tahap 4 (putuskan Q21 sampai Q23: pengaturan GUI, menu profil, dan launcher).
JANGAN baca docs/riset/. Baca AGENTS.md dan docs/PROGRESS.md dulu, lalu ikuti mode kerja sesuai lingkungan di AGENTS.md §4a
(sandbox atau workspace lokal). Matikan semua background task setelah selesai. "CI merah": AGENTS.md bagian 4b.
Tanpa trailer atribusi AI di pesan commit dan PR.
```
