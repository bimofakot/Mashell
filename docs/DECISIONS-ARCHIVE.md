# DECISIONS-ARCHIVE.md — Arsip keputusan & pertanyaan selesai

Berisi keputusan lama (`D*`) yang sudah tergantikan, direvisi, atau merupakan keputusan setup/tahap awal yang sudah lewat, serta pertanyaan terbuka (`Q*`) yang sudah terjawab. Penomoran asli dipertahankan agar referensi silang di dokumen lain tetap valid.

Keputusan yang masih aktif berlaku ada di [`docs/DECISIONS.md`](DECISIONS.md).

## Arsip keputusan (`D*`)

| # | Keputusan | Alasan & status arsip |
|---|---|---|
| D5 | Tray (ikon aplikasi latar) dan notifikasi ditunda. Kontrol musik di tahap akhir | **Direvisi oleh D51.** Tray minimal & flyout topbar dikerjakan di Tahap 4. |
| D7 | Dikerjakan bersama lewat chat, tanpa Qoder. Andra menjalankan build di PC-nya | Pilihan Andra (setup awal). |
| D9 | Explorer tetap berjalan. Taskbar Windows diatur auto-hide oleh Andra, dock mengambang di atasnya | **Digantikan oleh D26** (rencana sembunyikan taskbar penuh di Tahap 5). |
| D11 | Ikon bar memakai font Segoe MDL2 Assets bawaan Windows 10 | **Diubah sebagian oleh D25** (ikon Wi-Fi memakai `Path` Slint; ikon lain tetap Segoe MDL2 Assets). |
| D12 | Nama proyek: Mashell | **Dilengkapi oleh D23.** |
| D14 | Toolchain: Rust target `x86_64-pc-windows-msvc` dengan Visual Studio Build Tools (workload C++ minimal) | Menjawab Q2. Setup awal, sudah terpasang dan berjalan. |
| D17 | Tahap 1: tombol "×" kecil di kiri bar = keluar, hotkey darurat Ctrl+Alt+Q (thread sendiri). Callback pesan appbar ditunda | Keputusan sementara Tahap 1 (ketahanan pindah ke Tahap 3e, hapus "×" ke Tahap 5). |
| D18 | Launcher: hotkey Alt+Space, daftar dari `.lnk` Start Menu, tutup via Esc / kehilangan fokus (250 ms), jendela di-hide, cache ikon disk ditunda | Menjawab Q5, Q6, sebagian Q8. Bagian cache ikon **digantikan oleh D20**. |
| D19 | Perilaku ikon bar dari hasil uji Tahap 1 diterima apa adanya untuk saat ini | **Direvisi oleh D51** (diganti flyout buatan sendiri). |
| D24 | CI dipecah per job dengan gerbang `CI OK`, build dilewati untuk perubahan dokumen, serah terima lewat AGENTS.md + PROGRESS.md | Sudah diterapkan. Alur CI/PR terbaru ada di D38, D44, D49. |
| D28 | Cek pembaruan via WinHTTP, sekali saat start lalu sehari sekali, hanya memberi tahu lewat pil di bar (tidak mengunduh otomatis) | **Digantikan oleh D35**, lalu **D41**. |
| D30 | Alur git: satu topik satu branch satu PR, squash merge setelah `CI OK`, perintah PowerShell | **Direvisi oleh D44 dan D49** (1 PR per versi, *Create a merge commit*). |
| D32 | Serah hasil PR dalam satu blok teks di chat mengikuti `pull_request_template.md`, tanpa `Set-Clipboard` | **Direvisi sebagian oleh D44 dan D49** (aturan blok teks PR tetap di `AGENTS.md` 3.4). |
| D35 | Pembaruan otomatis: unduh `mashell.exe` + `.sha256` lewat `curl.exe` ke `%LOCALAPPDATA%\Mashell\update\`, tukar saat start berikutnya | **Diubah oleh D41** (unduh & pasang hanya setelah konfirmasi pengguna). |
| D46 | Alur PR per versi memakai squash merge ke `main`; status `cancelled` di `ci-ok` dianggap aman | **Direvisi oleh D49** (merge memakai *Create a merge commit*). |

## Arsip pertanyaan (`Q*` selesai)

| # | Pertanyaan | Jawaban / hasil |
|---|---|---|
| Q1 | Target versi Windows 10 | Selesai — D13 (LTSC 2021, build 19044.7943). |
| Q2 | Toolchain build Rust | Selesai — D14 (MSVC Build Tools). |
| Q3 | Renderer Slint | Selesai — D16 (`software`). |
| Q4 | Lisensi repo | Selesai — D22 (`GPL-3.0-only`). |
| Q5 | Hotkey & sumber daftar launcher | Selesai — D18 (`Alt+Space`, Start Menu `.lnk`). |
| Q14 | Gaya logo Mashell | Selesai — memilih `assets/logo-3-layers.svg` (Dark Zinc + Violet-Blue), diekspor ke `assets/mashell.ico` multi-ukuran. |
| Q6 | Penutupan launcher & cache ikon | Selesai — D18 & D20 (`apps.cache` via proses anak). |
| Q7 | Foto profil di launcher dan bar | Selesai — D50. |
| Q8 | Sembunyi vs hancurkan jendela launcher | Selesai — D18 & Tahap 2 (hide, +0,2 MB setelah 10× buka-tutup). |
| Q9 | Sembunyikan taskbar Windows penuh | Selesai — D26. |
| Q10 | Mekanisme cek pembaruan | Selesai — D28 → D35 → D41. |
| Q11 | Autostart Windows | Selesai — D27. |
| Q12 | Logo dan ikon aplikasi | Selesai — D29. |
| Q13 | Nilai bawaan `check_updates` | Selesai — D35 (aktif bawaan). |
| Q15 | Taskbar disembunyikan vs system tray | Selesai — D51 (tray minimal + flyout buatan sendiri). |
| Q16 | Pembaruan otomatis vs pemberitahuan | Selesai — D35 → D41 (konfirmasi pengguna). |
| Q17 | Penyimpanan pin hasil UI | Selesai — D45 (`%APPDATA%\Mashell\pins.toml`). |
| Q18 | Pemisahan PWA Chrome di dock | Selesai — PR #19 (`51f8c22`, AppUserModelID). |
| Q19 | Mode auto-hide dock & topbar | Selesai — D47 (`intellihide` + `topbar_hide_fullscreen`). |
| Q20 | Recycle Bin realtime | Selesai — D48 (`SHChangeNotifyRegister` + polling 60 dtk). |
| Q21 | Pengaturan Mashell | Selesai — D52 (GUI Slint *lazy* + hide). |
| Q22 | Menu profil & pil Update X | Selesai — D53. |
| Q23 | Launcher tampilan awal & pin default | Selesai — D54. |
| Q24 | Rancangan installer | Selesai — D40 (Inno Setup per-pengguna + portable). |
| Q25 | Alur pembaruan versi terpasang vs portable | Selesai — D41. |
| Q26 | Pembersihan data saat uninstall | Selesai — D42. |
