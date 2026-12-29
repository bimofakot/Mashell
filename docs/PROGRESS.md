# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.3** sudah rilis dan di-merge ke `main` (#10). Uji Windows 27 Des 2026 oleh Andra: potongan 4 lulus (klik ikon, Recycle Bin), CI hijau,
  dan **pembaruan otomatis terbukti**: 0.1.2 menawarkan pil "Update 0.1.3: mulai ulang", `mashell-new.exe` dan `pending.txt` terunduh dan terverifikasi.
  (Penukaran exe saat mulai ulang dan `mashell.exe.old`: belum dikonfirmasi Andra, tanyakan.)
- **Tahap 3 (dock) selesai secara fungsi.** Temuan uji dan permintaan fitur Andra dicatat di `ROADMAP.md` (Tahap 3b sampai 3e, 4, 5),
  `DECISIONS.md` (D36, D37, Q17 sampai Q24), dan riset di `RISET-FITUR.md`.
- Terbuka: Q14 (gaya logo), Q15 (taskbar vs tray), Q17 sampai Q24 (rancangan fitur baru).
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux (target Windows tidak bisa dipasang), jadi kode Win32 baru teruji lewat build Andra dan CI.

- **Alur kerja (29 Des 2026):** sinkronisasi GitHub di project knowledge tidak dipakai lagi (boros limit). Sesi baru mengambil file yang dibutuhkan lewat `curl` dari raw GitHub; `git clone --depth 1` hanya untuk build/uji kode dan setelah izin Andra.
- **Dokumen disesuaikan (29 Des 2026):** AGENTS.md (tabel pemicu baca, alur curl) dan PANDUAN-ANDRA.md (teks instruksi Project baru, langkah sync dihapus) sudah diperbarui. Andra menempel instruksi baru ke Project di claude.ai.
- **Riset (keputusan Andra, 29 Des 2026):** `docs/riset/` (13 file + indeks, hasil riset 28 Des) **diabaikan dulu**: jangan dibaca kecuali Andra memintanya, karena terlalu boros limit dan membuat pengerjaan tidak maju. Rujukan fitur yang dipakai sekarang: `docs/RISET-FITUR.md` (bagian yang relevan saja). Riset lanjutan nanti: satu file per sesi, setelah Andra memberi izin.
- **CI lapor ke PR (29 Des 2026, D38):** `lapor-pr` di `ci.yml` + `scripts/ci/komentar.py`, disiapkan di branch `ci/laporan-pr`, menunggu Andra menerapkan, push, dan memastikan komentar muncul di PR (uji nyata: sengaja buat satu langkah merah). Tata cara "CI merah": AGENTS.md bagian 4b.

## Langkah berikutnya

1. Andra: cek `where notepad` (dugaan penyebab pin Notepad gagal).
2. `fix/dock-polish`: pin bawaan yang tidak ada (log kode ShellExecuteW), klik ulang = minimize, rilis PATCH 0.1.4.
3. Spike AUMID (`--debug-windows` mencetak AUMID), lalu pemisahan PWA (Q18).
4. 3c klik kanan dan manajemen pin (butuh Q17), 3d auto-hide (Q19), 3e realtime dan ketahanan (Q20, D37).
5. Tahap 4: launcher, menu profil, Pengaturan (Q21 sampai Q23). Tahap 5: installer (Q24).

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
Lanjutkan Mashell: kerjakan Tahap 3b (branch fix/dock-polish, lihat ROADMAP bagian 3b).
Tanya Andra dulu dua hal: hasil `where notepad` (pin Notepad gagal) dan apakah penukaran exe 0.1.3 berhasil
(ada mashell.exe.old atau tidak).
Tugas: pin bawaan yang tidak ada (log kode ShellExecuteW), klik ulang ikon = minimize, rilis PATCH 0.1.4.
Rujukan fitur: docs/RISET-FITUR.md, bagian yang relevan saja. JANGAN baca docs/riset/ (diabaikan sampai Andra
memintanya; riset lanjutan hanya satu file per sesi dan setelah izin Andra).
Bila Andra bilang "CI merah": ikuti AGENTS.md bagian 4b (PR aktif saja, komentar laporan CI saja).
Cara kerja: tanpa project knowledge. Ambil file yang dibutuhkan lewat curl dari
https://raw.githubusercontent.com/bimofakot/Mashell/main/<path>. Baca AGENTS.md dan docs/PROGRESS.md; dokumen lain
sesuai tabel pemicu di AGENTS.md. git clone --depth 1 hanya untuk build/uji kode dan minta izin Andra dulu. Ikuti AGENTS.md (zip + blok PowerShell;
perubahan docs saja boleh push ke main; tanpa trailer atribusi).
```
