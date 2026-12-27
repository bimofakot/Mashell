# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.3** di branch `feat/dock-click` (belum di-merge). Rilis **0.1.2** sudah terbit dan lulus uji di Windows 10 LTSC (27 Des 2026):
  bar dan dock normal, `mashell.log` mencatat `cek pembaruan: sudah versi terbaru` ~16 detik setelah start. CI hijau.
- **Tahap 3 (dock)**: potongan 1 sampai 3 lulus uji. **Potongan 4 ditulis** (menunggu uji Andra): klik ikon (buka pin yang belum berjalan,
  aktifkan jendela, klik berulang berganti melingkar menurut urutan HWND), Recycle Bin di ujung kanan (tong digambar di `dock.slint`, isi ditanya
  tiap 10 detik lewat `SHQueryRecycleBinW`, klik membuka `shell:RecycleBinFolder`). Lulus fmt, clippy, dan 31 tes di Linux.
  BELUM teruji di Windows: `SetForegroundWindow` dari proses non-latar-depan (seharusnya boleh karena klik di dock memberi Mashell input terakhir),
  `SHQueryRecycleBinW`, tampilan sorot dan tong.
- **Pembaruan otomatis (D35)**: unduh/tukar belum terbukti. Buktinya rilis 0.1.3 ini: biarkan 0.1.2 berjalan, pil "Update 0.1.3" harus muncul.
- Ikon wifi di bar terkonfirmasi terpusat. Alt+Tab terkonfirmasi beres.
- Terbuka: Q14 (gaya logo), Q15 (taskbar vs tray). Detail kecil potongan 4 (urutan siklus, polling 10 detik) belum jadi D36, tanya Andra bila mau dicatat.
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux, jadi kode Win32 baru teruji lewat build Andra dan CI.

## Langkah berikutnya

1. Merge PR `feat/dock-click` setelah `CI OK` hijau. Rilis 0.1.3 terbit otomatis. Dengan 0.1.2 masih berjalan, cek pil "Update 0.1.3" di bar,
   klik atau mulai ulang, pastikan versi baru berjalan dan `mashell.exe.old` ada di sebelah exe.
2. Uji potongan 4 di Windows: klik pin belum jalan, klik app berjalan, klik berulang pada Chrome dua jendela, tong kosong/isi, klik tong.
3. Potongan ketahanan: `TaskbarCreated`, `ABN_POSCHANGED`, `ABN_FULLSCREENAPP`, naikkan lagi topmost, cek DPI (lihat ROADMAP Tahap 3).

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
Lanjutkan proyek Mashell. Tugas: Tahap 3 dock, potongan ketahanan, satu branch satu PR (feat/dock-resilience):
TaskbarCreated, ABN_POSCHANGED, ABN_FULLSCREENAPP, naikkan lagi topmost, cek DPI (ROADMAP Tahap 3).
Sebelum mulai: tanya Andra apakah PR potongan 4 (feat/dock-click, 0.1.3) sudah di-merge, CI hijau, rilis 0.1.3 terbit, apakah pil
"Update 0.1.3" muncul di 0.1.2 dan penukaran exe berhasil (ada mashell.exe.old), serta hasil uji klik dock dan Recycle Bin.
Bila ada temuan, perbaiki dulu di branch terpisah.

Cara kerja: baca dari project knowledge (GitHub sync). Jangan git clone kecuali benar-benar dibutuhkan, minta izin Andra dulu.
Judul dan deskripsi PR berupa blok teks mengikuti template PR, commit singkat (D32). Tanpa trailer atribusi di commit dan PR.
Blok PowerShell: `cargo clean -p mashell` sebelum `cargo run --release`; beri nama zip bila lebih dari satu. Docs digabung ke PR yang sama.
Status: potongan 1 sampai 4 dan pembaruan otomatis selesai ditulis. Cek `git log` di main agar tidak mengulang.
Keputusan terbuka: Q14, Q15. Jangan ubah DECISIONS.md tanpa bertanya.
File kunci: AGENTS.md, docs/PROGRESS.md, docs/DECISIONS.md (D31 sampai D35), src/dock.rs, src/dock_model.rs, src/win/windows_watch.rs, src/win/appbar.rs.
```
