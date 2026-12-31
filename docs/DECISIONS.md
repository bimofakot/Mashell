# DECISIONS.md — Catatan keputusan aktif

Nomor terakhir: **`D54`**, **`Q26`**. Keputusan baru ditambahkan di sini dengan nomor berikutnya; jangan menghapus atau menomori ulang ID lama.

Keputusan lama yang sudah tergantikan/setup awal serta pertanyaan `Q*` yang sudah terjawab diarsipkan di [`docs/DECISIONS-ARCHIVE.md`](DECISIONS-ARCHIVE.md).

## Keputusan aktif

| # | Keputusan | Alasan |
|---|---|---|
| D1 | Bahasa: Rust | Ringan, cepat, tanpa runtime besar. |
| D2 | Tanpa webview/Electron/Tauri | Seelen terukur 753,2 MB, 627,1 MB (sekitar 83%) berasal dari WebView2. |
| D3 | UI: Slint + crate `windows`. Logika sistem dipisah dari UI | Lebih cepat dibuat dari Direct2D murni, sudut membulat dan transparan mudah. Pemisahan logika memberi jalan pindah toolkit kalau RAM ternyata terlalu besar. |
| D4 | Urutan: bar atas → launcher → dock | Bar paling mudah dan langsung terasa. Dock paling rewel (memantau jendela). |
| D6 | Satu proses dengan tiga jendela (bar, launcher, dock) | Satu runtime berarti RAM lebih kecil daripada tiga proses. |
| D8 | Kontinuitas antar akun lewat repo GitHub + dokumen di folder `docs/` | Akun gratis bisa kena limit. Pindah akun tidak boleh membuat konteks hilang. |
| D10 | Wallpaper bukan urusan aplikasi. Pakai wallpaper statis dari Windows | Wallpaper Andra diam, tidak perlu fitur sendiri. |
| D13 | Target OS: Windows 10 Enterprise LTSC 2021 (21H2), build 19044.7943. API Windows 10 sampai 21H2 aman dipakai, termasuk `Windows.Media.Control` | Hasil `winver` Andra, 24 Des 2026. Menjawab Q1. |
| D15 | Repo: https://github.com/bimofakot/Mashell | Dibuat Andra, 24 Des 2026. |
| D16 | Renderer Slint: `software` (CPU). Femtovg/OpenGL dibuang dari `Cargo.toml` | Hasil ukur Tahap 0 (build rilis): software Private 3,8 MB / Working Set 16,0 MB vs femtovg 31,8 MB / 59,2 MB. |
| D20 | Pemindaian ikon dipindah ke proses anak (`mashell --build-cache`) yang menulis `%LOCALAPPDATA%\Mashell\apps.cache` lalu keluar. Proses utama hanya membaca cache (basi setelah 6 jam). Warna launcher ditulis eksplisit dan Palette dipaksa dark | Uji Tahap 2: ekstensi shell di proses utama menaikkan Private ke 40,1 MB; setelah dipindah turun menjadi 11,1 MB. |
| D21 | Versi tidak diburu. Mulai 0.1.0. PATCH sering, MINOR hanya untuk kemampuan besar yang utuh dan stabil atau perubahan yang memutus perilaku, 1.0.0 saat stabil. `CHANGELOG.md` format Keep a Changelog berbahasa Indonesia | Permintaan Andra, 24 Des 2026. |
| D22 | Lisensi repo: `GPL-3.0-only` (sesuai opsi GPLv3 Slint). Rilis dibuat otomatis oleh `release.yml` setelah CI lulus bila versi di `Cargo.toml` naik dan tag belum ada, memakai artefak CI | Alur rilis atas permintaan Andra, 24 Des 2026. |
| D23 | Paket Cargo, exe, dan folder data memakai `mashell` / `Mashell`. Dependabot mengelompokkan pembaruan minor+patch per ekosistem. Semua Action dipin ke SHA penuh | Dipilih Andra, 24 Des 2026. |
| D25 | Ikon wifi di bar digambar dengan elemen `Path` Slint, ikon lain tetap glyph Segoe MDL2 Assets (mengubah D11 hanya untuk satu ikon) | Glyph wifi Segoe MDL2 tidak simetris di dalam kotaknya. |
| D26 | Sembunyikan taskbar Windows sepenuhnya (menggantikan D9): simpan status auto-hide awal, set auto-hide lewat `ABM_SETSTATE`, sembunyikan `Shell_TrayWnd` & `Shell_SecondaryTrayWnd`, pulihkan saat keluar normal, panic, hotkey darurat, `--restore-taskbar`, dan `TaskbarCreated`. Tahap 5 | Disetujui Andra, 26 Des 2026 (syarat: tray minimal & flyout di D51 sudah siap). |
| D27 | Autostart: nilai `Mashell` di `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` berisi path exe (tanpa admin), opt-in lewat `config.toml` (`autostart = true`) dan `--autostart on/off`. Tahap 5 | Disetujui Andra, 26 Des 2026. |
| D29 | Logo dan ikon aplikasi buatan sendiri (bukan salinan Seelen), SVG sederhana diekspor ke `.ico` (16, 24, 32, 48, 256 px), disematkan lewat `build.rs` dengan `winresource` (`rc.exe`). Tahap 5 | Disetujui Andra, 26 Des 2026. Gaya logo: Q14. |
| D31 | Perubahan yang hanya menyentuh `.md` atau isi `docs/` boleh langsung di-commit dan di-push ke `main` tanpa branch/PR. Kode, workflow, dan skrip tetap lewat PR | Permintaan Andra, 26 Des 2026. |
| D33 | Rilis berisi `mashell.exe` dan `.sha256` (tanpa zip) serta installer `Setup.exe` + `.sha256` (D40). Catatan rilis memuat tautan ke LICENSE dan README | Permintaan Andra, 26 Des 2026. |
| D34 | Dock: ikon pin dibuat proses anak `--build-cache` ke `pins.cache`; proses utama hanya membaca (tanpa ikon tampil huruf awal). Jendela dikelompokkan per exe, urutan ikon tetap (pin `pins.toml`, lalu app lain) | Konsisten dengan D20 (RAM). |
| D36 | Dock, klik: klik berulang pada aplikasi berjendela banyak berganti melingkar menurut urutan HWND tetap, klik pertama memilih jendela paling atas. Aplikasi belum jalan dibuka via `ShellExecute`. Recycle Bin digambar di `dock.slint` | Permintaan Andra, 27 Des 2026. |
| D37 | Fitur ketahanan dock/bar (`TaskbarCreated`, `ABN_POSCHANGED`, `ABN_FULLSCREENAPP`, naikkan topmost) dan auto-hide bersifat OPSIONAL (aktif hanya bila dinyalakan di pengaturan/`config.toml`) | Permintaan Andra, 27 Des 2026. |
| D38 | Laporan CI otomatis ke PR: job `lapor-pr` di `ci.yml` menulis/memperbarui satu komentar tetap berpenanda berisi ringkasan status dan blok "Salin ke agent" saat gagal. Agent membacanya lewat `curl` ke API publik tanpa token | Disetujui Andra, 29 Des 2026. |
| D39 | Urutan kerja: installer & uninstaller diprioritaskan sebelum Tahap 3b sebagai Tahap 3.5 (sudah selesai di 0.1.4) | Permintaan Andra, 29 Des 2026. |
| D40 | Installer memakai Inno Setup: pasang per-pengguna di `%LOCALAPPDATA%\Programs\Mashell` (`PrivilegesRequired=lowest`, AppId tetap), dengan uninstaller dan pintasan. Versi portable tetap dirilis bersama `.sha256` | Jawaban Q24, 29 Des 2026. |
| D41 | Alur pembaruan (mengubah D35): cek dan beri tahu saja; versi terpasang unduh `Setup.exe`, cek SHA-256, konfirmasi, tutup Mashell, jalankan `/SILENT /NORESTART /CLOSEAPPLICATIONS`. Portable tetap tukar exe setelah konfirmasi. Sisa update dibersihkan | Jawaban Q25, 29 Des 2026. |
| D42 | Uninstall selalu menghentikan proses, memulihkan taskbar, menghapus autostart dan berkas program. Data `%LOCALAPPDATA%\Mashell\` dan `%APPDATA%\Mashell\` ditanyakan dulu, bawaan TIDAK dihapus | Jawaban Q26, 29 Des 2026. |
| D43 | Keluar rapi antarproses lewat named event `Local\MashellQuit` (`mashell --quit` dan installer menyalakannya) agar appbar (`ABM_REMOVE`) selalu dilepas; `taskkill /F` hanya cadangan | Temuan uji uninstall 29 Des 2026. |
| D44 | Optimasi trigger CI (bagian merge direvisi oleh D49): di CI, PR kode biasa cukup `meta` + `fmt` + `lint` (`clippy` + `cargo test`); `build --release` + Inno Setup + `smoke-setup.ps1` hanya jalan bila menyentuh `installer/**`, `scripts/ci/**`, `build.rs`, `Cargo.toml`, `Cargo.lock`, `.github/workflows/**`, atau `push` ke `main` / `workflow_dispatch` | Audit alur kerja, 30 Des 2026. |
| D45 | Penyimpanan pin hasil UI: disimpan di berkas terpisah `%APPDATA%\Mashell\pins.toml` (`dock_managed`, `[[dock]]`, `[[launcher]]`), sehingga `config.toml` tetap milik Andra dan komentarnya tidak hilang | Jawaban Q17, 30 Des 2026. |
| D47 | Mode auto-hide dock & topbar (Tahap 3d): dock bawaannya **smart auto-hide (intellihide)** (opsi `always`, `auto_hide` di `config.toml`); topbar sembunyi saat fullscreen (`topbar_hide_fullscreen = true`) | Jawaban Q19, 30 Des 2026. |
| D48 | Recycle Bin realtime & pelacakan jendela (Tahap 3e): pakai `SHChangeNotifyRegister` pada jendela pesan tersembunyi + polling cadangan lambat (60 dtk). Jendela Recycle Bin dipisah dari File Explorer di dock | Jawaban Q20, 30 Des 2026. |
| D49 | Strategi merge & laporan CI PR (merevisi D44 & D46): merge PR memakai **Create a merge commit**. Alur **1 PR per versi** dengan commit atomik terpisah per fitur/topik (Conventional Commits). `scripts/ci/komentar.py` selalu menulis/memperbarui komentar PR saat CI merah maupun hijau | Permintaan Andra, 30 Des 2026. |
| D50 | Identitas pengguna di bar & launcher: nama dari akun Windows aktif (fallback nama PC / `"Pengguna"`). Foto profil membaca foto akun Windows bila tersedia, fallback ke inisial | Keputusan Andra, 30 Des 2026 (Q7). |
| D51 | Taskbar, system tray, dan flyout topbar (merevisi D5 & D19): taskbar Windows disembunyikan penuh (D26) dengan syarat Mashell menyediakan system tray minimal dan flyout topbar buatan sendiri (suara, notifikasi, pengaturan cepat, Wi-Fi) yang seringan mungkin | Keputusan Andra, 30 Des 2026 (Q15). |
| D52 | Pengaturan Mashell: jendela GUI Slint tersendiri, dibuat *lazy* saat pertama dibuka lalu di-hide (bukan dihancurkan) saat ditutup agar RAM idle tetap irit | Keputusan Andra, 30 Des 2026 (Q21). |
| D53 | Menu profil & pil "Update X": klik nama/foto profil di bar & launcher membuka dropdown (*Pengaturan Mashell, Kunci, Keluar akun, Daya, Mulai ulang/Keluar Mashell, Tentang*). Warna aksen pil "Update X" disesuaikan setelah Q14 final | Keputusan Andra, 30 Des 2026 (Q22). |
| D54 | Tampilan awal & pin default launcher: selalu kembali ke tampilan pin saat dibuka ulang. Sediakan daftar pin default aplikasi umum yang otomatis disembunyikan bila tidak terpasang. Set ikon lengkap open-source dikerjakan paling akhir | Keputusan Andra, 30 Des 2026 (Q23). |

## Pertanyaan terbuka

| # | Pertanyaan | Kapan diputuskan |
|---|---|---|
| Q14 | Gaya logo Mashell (bentuk, warna, kesan). Agent akan mengajukan 2 sampai 3 usulan SVG saat Tahap 5 | Ditunda ke Tahap 5 |
