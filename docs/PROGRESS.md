# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.3** sudah rilis dan di-merge ke `main` (#10). Uji Windows 27 Des 2026 oleh Andra: potongan 4 lulus (klik ikon, Recycle Bin), CI hijau,
  dan **pembaruan otomatis terbukti**: 0.1.2 menawarkan pil "Update 0.1.3: mulai ulang", `mashell-new.exe` dan `pending.txt` terunduh dan terverifikasi.
  (Penukaran exe saat mulai ulang dan `mashell.exe.old`: belum dikonfirmasi Andra, tanyakan.)
- **Tahap 3 (dock) selesai secara fungsi.** Temuan uji dan permintaan fitur Andra dicatat di `ROADMAP.md` (Tahap 3b sampai 3e, 4, 5),
  `DECISIONS.md` (D36, D37, Q17 sampai Q24), dan riset di `RISET-FITUR.md`.
- **Temuan paling penting: bug Alt+Tab di 0.1.3** (Alt+Tab langsung memilih satu jendela, tidak bisa menahan Alt sambil Tab berulang). Penyebab BELUM diketahui.
  Andra diminta menjalankan matriks uji T1 sampai T6 di `RISET-FITUR.md` bagian 1. Hasil T1 (tanpa Mashell) dan T2 (hanya 0.1.2) paling menentukan.
- Temuan lain: pin Notepad bawaan (dugaan: `notepad.exe` tidak ada di PC itu), PWA YouTube Music tergabung dengan Chrome biasa, klik ulang belum meminimalkan.
- Terbuka: Q14 (gaya logo), Q15 (taskbar vs tray), Q17 sampai Q24 (rancangan fitur baru).
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux (target Windows tidak bisa dipasang), jadi kode Win32 baru teruji lewat build Andra dan CI.

## Langkah berikutnya

1. Andra: jalankan matriks uji Alt+Tab (T1 sampai T6) dan laporkan. Cek juga `where notepad`.
2. `fix/alt-tab`: diagnosis dengan `--debug-alt-tab`, lalu perbaikan, rilis PATCH 0.1.4. Bersama (atau PR terpisah) pin bawaan yang tidak ada, klik ulang = minimize.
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
Lanjutkan proyek Mashell. Tugas: bug Alt+Tab di 0.1.3, satu branch satu PR (fix/alt-tab), rilis PATCH 0.1.4 bila pantas.
Baca docs/RISET-FITUR.md bagian 1 (matriks uji T1 sampai T6, rencana --debug-alt-tab) dan ROADMAP Tahap 3b.
Sebelum mulai: tanya Andra hasil T1 (tanpa Mashell), T2 (hanya 0.1.2), T3 (mouse jauh dari dock), `where notepad`, dan apakah penukaran exe
setelah "Update 0.1.3: mulai ulang" berhasil (ada mashell.exe.old). Jangan menebak perbaikan tanpa log yang menunjuk sebabnya.
Setelah bug Alt+Tab: pin bawaan yang tidak ada (log kode ShellExecuteW), klik ulang = minimize, spike AUMID untuk PWA (Q18).

Cara kerja: baca dari project knowledge (GitHub sync). Jangan git clone kecuali benar-benar dibutuhkan, minta izin Andra dulu.
Judul dan deskripsi PR berupa blok teks mengikuti template PR, commit singkat (D32). Tanpa trailer atribusi di commit dan PR.
Blok PowerShell: `cargo clean -p mashell` sebelum `cargo run --release`; beri nama zip bila lebih dari satu. Docs digabung ke PR yang sama.
Status: Tahap 3 selesai fungsi (0.1.3, pembaruan otomatis terbukti). Cek `git log` di main agar tidak mengulang.
Keputusan terbuka: Q14, Q15, Q17 sampai Q24. Jangan ubah DECISIONS.md tanpa bertanya.
File kunci: AGENTS.md, docs/PROGRESS.md, docs/ROADMAP.md, docs/DECISIONS.md (D31 sampai D37), docs/RISET-FITUR.md, src/dock.rs, src/dock_model.rs, src/win/windows_watch.rs, src/win/window.rs.
```
