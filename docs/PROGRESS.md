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

- **Riset (28 Des 2026):** `docs/riset/` berisi 13 file + indeks; 7 topik belum diriset, sebagian file masih ringkas. Belum diperiksa silang/diuji.

## Langkah berikutnya

0. Lanjutkan riset yang tertunda (lihat `docs/riset/README.md`).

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
Lanjutkan riset Mashell. Kondisi: docs/riset/ berisi 13 file + README.md (indeks). Tugas: (1) tulis 7 file yang belum ada:
ketahanan-shell (RESI), pengaturan-config (CONF, dengan tabel kunci pengaturan), autostart-installer-pembaruan (DIST),
keamanan-diagnostik (DIAG), musik-media (MEDIA), tray-sistem (TRAY), notifikasi (NOTIF). (2) Perdalam file ringkas
(animasi, performa, slint, tema/aksesibilitas, launcher, ikon/cache, bar atas, kontrol sistem, pratinjau dan menu dock):
detail kecil yang hilang, verifikasi klaim [belum terverifikasi]. Format ikuti docs/riset/dock.md. Perbarui README.md.
Hemat batas pemakaian: maksimal dua agent sekaligus, tiap file langsung disimpan, tanpa overriset.
Setelah riset selesai, baru Tahap 3b (fix/dock-polish, lihat ROADMAP): tanya dulu hasil `where notepad` dan apakah
penukaran exe 0.1.3 berhasil (mashell.exe.old).
Cara kerja: baca dari project knowledge; git clone hanya bila perlu dan minta izin Andra. Ikuti AGENTS.md
(zip + blok PowerShell; perubahan docs saja boleh push ke main; tanpa trailer atribusi).
```
