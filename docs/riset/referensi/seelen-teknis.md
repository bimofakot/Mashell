# Seelen UI — API, Jebakan & Sumber

## 4. API dan teknik Windows 10

- **Thumbnail live**: `DwmRegisterThumbnail` / `DwmUpdateThumbnailProperties` / `DwmUnregisterThumbnail`, `dwmapi.dll`, Windows Vista ke atas. Jendela tujuan harus milik proses pemanggil (atau desktop), kedua jendela top-level, dan harus di-unregister dari proses yang sama `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail]`. Jebakan: jendela proses elevated `[perlu uji]` (sumber tidak membahas).
- **Cloaked**: `DwmGetWindowAttribute(DWMWA_CLOAKED)` tidak didukung di Windows 7 ke bawah, nilai `DWM_CLOAKED_APP 0x1`, `SHELL 0x2`, `INHERITED 0x4` `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute]`. `DWMWA_WINDOW_CORNER_PREFERENCE` khusus Windows 11 build 22000 (dilarang bagi Mashell).
- **Jump list (baca punya aplikasi lain)**: `ICustomDestinationList` hanya untuk menyusun list milik sendiri, Windows 7+ `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-icustomdestinationlist]`. Seelen membaca file jump list dan memakai interface internal `IAutomaticDestinationList` (varian Windows 7/8 dan Windows 10 build 10547+) `[sumber: kode Seelen, jump_lists/application/windows/pinning.rs]`, tidak terdokumentasi `[belum terverifikasi]` untuk stabilitas di 19044 `[perlu uji]`.
- **Overlay icon / progress / thumbnail toolbar**: `ITaskbarList3` (Windows 7), butuh pesan `TaskbarButtonCreated`. Overlay per grup, satu terakhir saja yang tampil `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions]`. Aplikasi lain mengirim ke taskbar asli, jadi pihak shell pengganti tidak menerimanya tanpa hook `[analisis agent]`.
- **Flashing**: `FlashWindow` / `HSHELL_FLASH` lewat `RegisterShellHookWindow` `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar]` (halaman hanya menyebut `FlashWindow`; `HSHELL_FLASH` `[belum terverifikasi]`).
- **Layar penuh**: lihat bagian 2.7 (heuristik Seelen), dan `SHQueryUserNotificationState`, `ABN_FULLSCREENAPP` di RISET-FITUR.md bagian 5.
- **Autostart tanpa admin**: `HKCU\...\Run` (D27) berlawanan dengan Seelen yang memakai Task Scheduler berelevasi. `[analisis agent]`: Run key cukup dan tanpa admin; tidak ada penundaan seperti tugas terjadwal tapi Windows menunda aplikasi Run key beberapa detik setelah desktop muncul `[perlu uji]`.
- **WPN (badge notifikasi)**: basis data `wpndatabase.db` mode WAL, skema stabil sejak Windows 10 1607, tidak terdokumentasi `[sumber: komentar kode Seelen wpn_service.rs]`.

## 5. Jebakan dari proyek lain (isu Seelen)

Judul isu terbaca lewat pencarian REST (`gh api search/issues`); isi isu tidak bisa dibuka dari sandbox (akses repo ditolak), jadi detail di bawah hanya dari judul dan changelog `[belum terverifikasi: isi isu]`. Semua tautan: `https://github.com/eythaann/Seelen-UI/issues/<nomor>`.

| Tema | Isu | Pelajaran untuk Mashell |
|---|---|---|
| RAM/CPU | #2044, #1827, #1081, #1888 (waveform membuat memori WebView naik terus), #1953 (CPU tinggi karena tangkapan pratinjau sering + update tray, v2.8.10), #1391 (CPU naik setelah 2.5.0), #1628 (CPU ~500% setelah layar mati otomatis), #1136 (CPU melonjak saat screensaver), #1344 (I/O disk terus-menerus, merusak SSD) | Hindari polling, hindari tulis disk berkala; uji layar mati/screensaver/idle panjang |
| Kebocoran | #2149 (cache ikon tray tumbuh tanpa batas), #2129 (346 ribu berkas PNG di %TEMP%, 3,7 GB dalam 3 hari), #2146 (popup bluetooth membocorkan handle) | Cache ikon wajib punya batas dan pembersihan; ukur handle count, bukan hanya RAM |
| Dock tidak muncul | #727, #916, #457 ("Can't see apps on taskbar"), #262 (skala 175%), #19 (tak responsif pada 2+ monitor) | Selalu ada jalur diagnosis; log jelas |
| Auto-hide macet | #1972 (state machine auto-hide macet permanen karena id monitor beku), #1993 (toolbar Always tak bisa dimunculkan saat jendela maksimal di depan), #1644 (toolbar tak dihitung saat maksimalkan), #1593 (toolbar menutupi ikon desktop) | State auto-hide harus murni dan dites; selalu sediakan jalan keluar (hotkey) |
| Layar penuh | #59, #1327, #179 ("aplikasi layar penuh perlu dua klik untuk dibuka lagi") | Uji keluar-masuk layar penuh |
| Explorer/tray | #762 (UI hilang setelah kunci/tidur), #1885 (ikon tray hilang saat restart bila aplikasi mengabaikan TaskbarCreated), #2005 (explorer error "Class not registered" saat boot), #1968 (loop sembunyikan taskbar membuat Explorer crash di Windows 10) | Jangan menyembunyikan taskbar dalam loop; pulihkan setelah sleep/lock (WM_WTSSESSION_CHANGE, WM_POWERBROADCAST) |
| Ikon | #544 (ikon tray salah, 16 komentar), #1309 (ikon .lnk basi), #1138 (ikon rusak di menu dock), #1113 (merusak ikon pin di taskbar asli) | Kunci cache menurut target + mtime |
| LTSC | #103 ("tidak jalan di LTSC 21H2", tutup), #1304 ("title bar Tauri tak terduga", 18 komentar) | Uji di LTSC 19044 sebelum rilis |
| Flicker | #2107 (seluruh layar berkedip saat power menu dibuka), #1808 (Win+Tab ditahan memicu toggle viewer), #2147 (klik cepat pada popup menutup lalu membuka lagi) | Debounce toggle popup, jangan buka/tutup ganda |
| Animasi vs klik | #992 (ikon toolbar butuh dua klik karena animasi menggeser), #1490 (klik tunggal malah memicu drag saat panel terkunci) | Hitbox harus stabil selama animasi; ambang jarak sebelum drag |
| Jump list | #2121 (share jaringan tak terjangkau membuat klik diabaikan) | Thread dan timeout |
| Autostart | #723, #367, #1406 | Verifikasi Run key setelah login, tulis log boot |
| Multi-monitor | #1512 (duplikasi instance saat jendela pindah antar layar), #1893 (grup per monitor), #1082 (layar sekunder reset saat DRM video) | Bukan prioritas (monitor tunggal) |
| Fitur diminta | #1990 (jump list), #2118 (hot corner), #2141 (preload popup supaya tidak ada jeda), #1471 (polling rate), #235 (hover highlight) | Daftar pemanis P3 |

## 6. Pertimbangan untuk Mashell

- **RAM (D2, D16, ROADMAP target < 80 MB)**: pelajaran paling berguna dari Seelen adalah sumber RAM/CPU-nya (satu WebView per widget, tangkapan pratinjau, polling, cache PNG). Mashell sudah di jalur yang benar (Private 11 MB, D20). Anggaran yang perlu dijaga: pratinjau jendela (pakai DWM thumbnail, bukan bitmap), jendela Pengaturan (lazy, Q21), popup menu klik kanan (Q: `PopupWindow` Slint vs jendela kecil).
- **Bertabrakan dengan D5/D26/Q15**: Seelen menutup celah tray lewat widget tray dan menyuntik DLL. Mashell tanpa admin tidak bisa meniru penyembunyian taskbar permanen tanpa celah (hover tepi, window alert). D26 memakai `SW_HIDE` + auto-hide; isu #1968 menunjukkan risiko loop saat menyembunyikan taskbar berulang. Rekomendasi uji: sembunyikan sekali, daftarkan ulang hanya pada `TaskbarCreated`, jangan polling `[analisis agent]`.
- **Q19 (auto-hide)**: nilai bawaan Seelen untuk dock adalah `OnOverlap` dan toolbar `Never`; Mashell berencana bawaan "selalu tampil" (D37 opsional). Delay 100/800 ms patut dipakai sebagai titik awal. Perilaku tambahan yang memengaruhi desain: selalu tampil saat drag, saat Apps Menu terbuka, dan saat ada permintaan perhatian.
- **D34/D36**: urutan siklus di Seelen berdasarkan jendela terakhir diklik cepat, jendela aktif, lalu urutan dock; Mashell memakai urutan HWND tetap. Ada beda kecil: Seelen memilih jendela dengan fokus terakhir paling baru bila aplikasi belum aktif. Pertimbangkan untuk klik pertama (D36 sudah "jendela paling atas").
- **Q21/Q22/Q23**: `defaultView` Apps Menu Seelen = `favorites`, mendukung usul Andra (tampilan awal pin). Pengaturan Seelen dipecah per widget dengan formulir otomatis dari berkas deklarasi; Mashell bisa meniru model data: satu daftar kunci + bawaan di satu tempat sehingga config.toml dan GUI memakai sumber yang sama.
- **D27 (autostart)**: Run key tanpa admin sudah lebih sederhana daripada tugas terjadwal berelevasi Seelen. Pastikan juga hentikan autostart dengan jelas.
- **Ikon**: Seelen memakai paket ikon dan editor; Mashell cukup cache dari proses anak. Perbaiki kasus ikon basi.
- Lisensi: Seelen GPL (sama dengan Mashell GPL-3.0-only) tapi tetap jangan salin kode/aset, hanya perilaku.

## 7. Usul pertanyaan terbuka untuk Andra

- **Pratinjau jendela di dock**: pakai thumbnail DWM langsung (live, RAM kecil) atau tanpa pratinjau di v1? Pilihan: live DWM / tanpa pratinjau / hanya judul jendela.
- **Hitbox dan auto-hide topbar**: apakah bar ikut bisa sembunyi otomatis atau hanya saat layar penuh?
- **Klik tengah pada ikon dock**: buka instance baru (bawaan Seelen) atau tutup jendela?
- **Pintasan Win+angka untuk dock**: perlu, dengan risiko bentrok dengan Explorer?
- **Impor pin dari taskbar Windows** saat pertama jalan: ya/tidak?
- **Bahasa antarmuka**: hanya Indonesia, atau Indonesia + Inggris?

## 8. Sumber (diakses 27 Des 2026)

- Resmi/komunitas — halaman rilis: https://seelen.io/apps/seelen-ui/releases/ (daftar versi dan tanggal)
- Resmi — halaman produk: https://seelen.io/apps/seelen-ui (fitur, ketersediaan Store; tidak menyebut lisensi)
- Kode — clone dangkal https://github.com/eythaann/Seelen-UI, commit 23 Des 2026, berkas: `changelog.md`, `libs/core/src/state/settings/mod.rs`, `libs/core/src/state/weg_items.rs`, `libs/core/src/state/toolbar_items.rs`, `src/static/widgets/*/metadata.yml`, `src/ui/svelte/weg/*`, `src/background/system_modules/app_previews/*`, `src/background/platform/startup`, `src/hook_dll/src/taskbar_guard.rs`
- Komunitas — isu: pencarian REST https://api.github.com/search/issues?q=repo:eythaann/Seelen-UI (judul saja)
- Resmi Microsoft: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail , https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute , https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-icustomdestinationlist , https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions , https://learn.microsoft.com/en-us/windows/win32/shell/taskbar
