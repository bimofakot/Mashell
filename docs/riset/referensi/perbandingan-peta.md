# Perbandingan Shell, Dock, Bar, dan Launcher Lain — Riset Mashell

Dibuat 27 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D2, D5, D9/D26, D18, D34, D36, D37, Q15, Q19, Q21, Q23, Tahap 3b–5

Penanda klaim: `[sumber]` ada tautan, `[analisis agent]` kesimpulan agent, `[perlu uji]` harus dibuktikan di Windows, `[belum terverifikasi]` tidak ada sumber primer yang berhasil dibuka (halaman terkait diblokir atau tidak terbaca di sandbox, atau saya hanya mengandalkan pengetahuan umum).

## 1. Ringkasan

Produk pembanding terbagi lima keluarga: (a) bar/widget (Rainmeter, YASB, Zebar) yang menggambar sendiri, (b) tiling WM dengan bar (Komorebi, GlazeWM), (c) patch/mod shell asli (Windhawk, ExplorerPatcher, StartAllBack, Start11, 7+ Taskbar Tweaker, TaskbarX, Open-Shell) yang menyuntik atau mengubah Explorer, (d) dock mandiri (RocketDock, ObjectDock, Nexus) dan (e) launcher (PowerToys Run/Command Palette, Flow Launcher) plus patokan macOS. Mashell berada di (a)+(d)+(e) tanpa menyuntik Explorer. Standar minimum yang diharapkan pengguna dari dock berfungsi taskbar: ikon pin + berjalan, penanda aktif, klik berganti/minimize, klik kanan (jump list), pratinjau, auto-hide, layar penuh, restart Explorer. Temuan baru yang penting: PowerToys Command Palette sekarang punya "Dock" resmi Microsoft berbasis AppBar, dan YASB 3 punya layanan Taskbar lengkap (thumbnail live, id aplikasi berbasis AUMID/path/hwnd, aktivasi yang meminimalkan bila sudah di depan) yang bisa jadi acuan perilaku murni.

## 2. Peta perilaku standar

### 2.1 Tabel ringkas produk

| Produk | Jenis / teknologi | Status (Des 2026) | Sorotan yang relevan |
|---|---|---|---|
| Rainmeter | Skin desktop, C++ GPL-2.0 | Aktif (push terakhir 24 Des 2026, 6,3 ribu bintang); 4.5.x `[sumber: pencarian repo GitHub, https://rainmeter.net/release-4-5-0]` | Game Mode (hentikan CPU/GPU/disk/jaringan saat game layar penuh), Safe Start (tahan Ctrl), auto-update, instal senyap, Windows 7–11 |
| YASB | Bar, Python + QML (PyQt6), tidak ada lisensi eksplisit di README | Aktif (27 Des 2026) | ~60 widget, widget Taskbar dengan thumbnail live, `auto_hide`, `hide_on_fullscreen`, `reserve_space`, animasi slide/fade, Windows 10 dan 11 `[sumber: docs repo]` |
| Zebar | Widget, Rust + Tauri webview, GPL-3.0 | Aktif ringan (26 Sep 2026) | Penyedia data (cpu, memory, battery, network, media, systray, komorebi, glazewm), pack widget `zpack.json`, marketplace `[sumber: README]` |
| Komorebi | Tiling WM, Rust, lisensi Komorebi 2.0.0 (bukan OSS biasa, penggunaan komersial berbayar) | Aktif (20 Des 2026, 15,5 ribu bintang) | `komorebi-bar` bawaan, filosofi "modifikasi OS sesedikit mungkin, opt-in" `[sumber: README, LICENSE.md]` |
| GlazeWM | Tiling WM, Rust, GPL-3.0 | 20 Jun 2026 | Pasangan Zebar, konfigurasi YAML `[sumber: README]` |
| Windhawk | Pasar mod, C++ (GPL-3.0) | Aktif (3 Des 2026) | Mod taskbar: styler, ukuran ikon, jam kustom, klik tengah tutup `[sumber: README]` |
| ExplorerPatcher | Patch DLL untuk Windows 11, C | Aktif (20 Nov 2026), GPL-2.0, rilis 26100.9711.71 | Mengembalikan taskbar/Start/Alt+Tab Windows 10 di Windows 11. Instalasi minta elevasi dan menutup `explorer.exe` `[sumber: README, CHANGELOG]` |
| StartAllBack | Patch Start/taskbar, Windows 7–11, berbayar ($5/PC) | Aktif | Opsi dikelompokkan Desktop/Start/Search/Taskbar, pratinjau langsung perubahan `[sumber: windowsreport.com]` |
| Start11 | Start/taskbar, berbayar mulai $10 | v3 dirilis 9 Des 2026 | Grup aplikasi, separator, toolbar, 15 gaya taskbar baru, "Taskbar Islands" gaya dock `[sumber: PR Newswire via Morningstar]` |
| Open-Shell | Start menu klasik, GPL | Dikelola komunitas | Komponen bisa dipilih saat instal, pemeriksa update bisa dimatikan, animasi menu bisa diatur `[sumber: wiki FAQ]` |
| RocketDock | Dock klasik, freeware | Tidak aktif, versi terakhir 1.3.5 `[belum terverifikasi: tanggal]` | Zoom, auto-hide, skin, docklet |
| ObjectDock | Dock Stardock | `[belum terverifikasi]` | Dock klasik, tab/dock ganda (Plus) |
| Nexus (Winstep) | Dock, gratis personal; Ultimate $29,95 | Aktif `[sumber: https://winstep.net/nexus.asp]` | Efek zoom/bounce/swing/spin, auto-hide, multi-monitor DPI per monitor, thumbnail dokumen, task grouping, Windows 7–11 |
| TaskbarX | Memusatkan ikon taskbar | Aktif tapi terbatas ke Windows 10 | 42 animasi, kecepatan animasi, offset tengah, gaya transparan/blur/akrilik, tugas terjadwal untuk startup `[sumber: README]` |
| 7+ Taskbar Tweaker | Tweak taskbar (Windows 7/8/10) | Tidak mendukung taskbar Windows 11 | Grouping, klik tengah, scroll, matikan thumbnail, suntik DLL ke Explorer, hanya entri registri sendiri `[sumber: https://ramensoftware.com/7-taskbar-tweaker/comment-page-6]` |
| PowerToys Run | Launcher | Digantikan Command Palette | Alt+Space, plugin berawalan, kill proses, sembunyikan di layar penuh, pilih monitor `[sumber: learn.microsoft.com]` |
| PowerToys Command Palette | Launcher + Dock | Aktif | Win+Alt+Space, ekstensi, **Dock** `[sumber: learn.microsoft.com]` |
| Flow Launcher | Launcher, C# (MIT) | Aktif (25 Des 2026) | Alt+Space, plugin store, panel pratinjau F1, Game Mode, Dialog Jump, Windows 10 ke atas `[sumber: README]` |
| Taskbar + Start Windows 10 | Bawaan | Patokan perilaku | Lihat 2.3 |
| macOS Dock/Launchpad/Spotlight | Patokan | Patokan perilaku | Lihat 2.4 |

### 2.2 Perilaku detail per keluarga

**Dock berfungsi taskbar (YASB Taskbar, Nexus, Start11, taskbar Windows 10)**
- YASB mendefinisikan aplikasi dengan id berstrata: `aumid:<app id>`, `explorer:<folder>`, `path:<exe>` (plus argumen untuk aplikasi yang dibedakan lewat argumen), atau `window:<hwnd>` bila tak bisa dibedakan. Urutan: pin lebih dulu sesuai urutan pin, lalu sisanya menurut urutan buka `[sumber: https://github.com/amnweb/yasb/blob/main/docs/services/(Service)-Taskbar.md]`. Ini langsung menjawab Q18 (pisahkan PWA lewat AUMID) dan memberi pola cadangan.
- Properti jendela yang dilacak: `hwnd`, judul, ikon, proses, kelas, aktif, **flashing**, minimized, **cloaked**, `canMinimize`. Jendela tanpa judul atau tanpa proses dibuang. Penyaringan: `onlyVisible` (buang cloaked, mis. di desktop virtual lain), `strictFiltering` (buang jendela yang tak bisa di-minimize, bawaan true), daftar abaikan menurut kelas/proses/judul `[sumber: YASB docs]`.
- `activate(hwnd)`: bila diminimalkan, pulihkan dan bawa ke depan lalu fokus ke dialog terakhir yang ditampilkannya; bila sudah foreground (atau jendela yang dimilikinya foreground) dan bisa diminimalkan, **minimalkan**; selain itu bawa ke depan. `focus(hwnd)` tidak pernah meminimalkan (dipakai untuk drag file ke tombol). `close(hwnd)`: minta tutup seperti tombol X, bila macet kirim pesan close, lalu pilihan terakhir minta Windows mengakhiri tugas `[sumber: YASB docs]`.
- Menu klik kanan: item khusus per aplikasi (Edge/Chrome/Firefox: jendela baru dan jendela privat; VS Code: jendela baru; Windows Terminal: sampai 20 profil; Explorer: sampai 10 folder Quick Access; Recycle Bin: jumlah item dan byte) `[sumber: YASB docs]`.
- `peek(hwnd)`: pudarkan desktop agar hanya satu jendela terlihat (Aero Peek); tersedia hanya pada build yang mendukung (`peekAvailable`) `[sumber: YASB docs]`.
- Taskbar Windows 10 (patokan, dari dokumen Taskbar Extensions Microsoft): jump list (tugas, kategori, recent/frequent), thumbnail toolbar maks 7 tombol, overlay icon (satu per grup), progress bar pada tombol, thumbnail kustom per tab, `FlashWindow` `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions]`. Sisanya (urutan drag, Shift+klik buka instance baru, Ctrl+Shift+klik admin, Win+angka, klik tengah, peek saat hover pratinjau, penggabungan label) adalah perilaku yang saya kenal tetapi belum diverifikasi lewat sumber primer di sesi ini `[belum terverifikasi]`.
- ExplorerPatcher menyediakan opsi taskbar Windows 10: posisi (bawah, kiri, kanan, atas), tombol Search/Task View/Show Desktop bisa ditampilkan/disembunyikan, auto-hide, gabung ikon (jangan gabung, selalu gabung label tersembunyi, gabung saat penuh), ikon besar/kecil, jam dua baris atau satu baris dengan detik opsional `[sumber: https://github.com/creeper-0910/ExplorerPatcher-jp/wiki/All-features]`. Itu daftar opsi yang sudah dianggap "standar" oleh pengguna taskbar Windows 10.

**Bar atas (YASB, Zebar, komorebi-bar, Rainmeter)**
- Konfigurasi bar YASB (nilai bawaan `[sumber: docs/Configuration.md]`): `edge` top, `thickness` 40, `margin` 0, `reserve_space` false (jendela maksimal berhenti di bar bila true), `always_on_top` false, `hide_on_fullscreen` false (butuh always_on_top), `auto_hide` never/always/maximized, `animation` slide 200 ms (alternatif fade/none), `backdrop` blur butuh Windows 11. Satu jendela bar per monitor, bar baru dibuat ulang saat monitor dipasang/dicabut.
- Widget YASB yang menjadi standar de facto bar: Clock, CPU, Memory, GPU, Disk, Battery, Network traffic, WiFi, Bluetooth, Volume, Microphone, Media, Systray, Language, Notifications, Power menu, Recycle Bin, Virtual desktops, Window switcher, Active window title, Launchpad, Quick Launch, Weather `[sumber: docs/Widgets.md]`. Komorebi-bar punya applications, battery, cpu, date, keyboard, media, memory, network, storage, systray, time, update `[sumber: kode komorebi-bar/src/widgets]`. Zebar menyediakan provider audio, battery, cpu, date, disk, host, ip, keyboard, media, memory, network, systray, weather `[sumber: kode zebar/packages/client-api/src/providers]`.
- Filosofi Komorebi: opt-in dan sesedikit mungkin mengubah OS `[sumber: README]`. Selaras dengan D37.
- Rainmeter: Game Mode berhenti total saat game layar penuh; Safe Start memuat tanpa skin bermasalah (tahan Ctrl) `[sumber: rainmeter.net/release-4-5-0]`.
- YASB: pembacaan konfigurasi di-watch dan dimuat ulang tanpa restart; konfigurasi salah tidak menjatuhkan bar yang sedang berjalan; log dirotasi pada 1 MB dengan 5 berkas arsip; satu instance saja; `yasbc log` mengikuti log `[sumber: docs/Getting-Started.md, Troubleshooting.md]`.

**Launcher (PowerToys Run/Command Palette, Flow Launcher, Start Windows 10)**
- PowerToys Run: Alt+Space, plugin berawalan (`=` kalkulator, `>` shell, `?` pencarian file, `<` window walker, `$` pengaturan Windows), pengaturan: abaikan pintasan saat layar penuh, jumlah hasil sebelum scroll, bersihkan kueri saat dibuka, pilihan monitor (utama/kursor/jendela fokus), tema, ukuran teks, thumbnail berkas (bisa memengaruhi kecepatan), Ctrl+Shift+Enter jalankan admin, Ctrl+Shift+E buka folder, Tab lewati hasil dan tombol konteks `[sumber: https://learn.microsoft.com/en-us/windows/powertoys/run]`. Peringatan sumber: pintasan tak bekerja di jendela elevated kecuali memakai hook keyboard terpusat.
- Command Palette: Win+Alt+Space, ekstensi, beranda dengan perintah yang di-pin, bookmark, dan **Dock** `[sumber: https://learn.microsoft.com/en-us/windows/powertoys/command-palette/overview]`.
- Flow Launcher: Alt+Space, panel pratinjau F1, pengaturan Ctrl+I, ukuran jendela, animasi, suara, tema, "Always Preview", Game Mode, hasil berprioritas, tambah pencarian ikon `[sumber: README]`.
- Perilaku pembanding yang konsisten: kotak pencarian muncul di tengah atas, ketik langsung mencari (sudah ada di launcher Mashell), Esc menutup, hasil pertama dipilih otomatis, Enter membuka, ada konteks untuk "buka sebagai admin" dan "buka folder".

**Mod/patch Explorer (Windhawk, ExplorerPatcher, 7+ TT, StartAllBack, Start11)**
- Semua menyuntik DLL atau mengubah komponen Explorer; 7+ Taskbar Tweaker menyatakan sendiri menyuntik DLL ke Explorer dengan hooking dan subclassing dan hanya menulis registri HKCU sendiri `[sumber: ramensoftware.com]`. ExplorerPatcher minta elevasi saat instal dan menutup `explorer.exe` `[sumber: README]`. Perubahan build Windows sering merusaknya: CHANGELOG ExplorerPatcher dipenuhi perbaikan "pattern scan keep-ups" per build (mis. taskbar crash saat layar penuh pada build 26220+, #5191) `[sumber: CHANGELOG.md di repo]`.
- Pelajaran bagi Mashell: pendekatan sendiri (jendela appbar sendiri, bukan patch) lebih tahan terhadap pembaruan Windows, dengan harga tidak bisa mengambil fitur internal taskbar (badge, preview asli, jump list asli).

**Dock mandiri klasik (RocketDock, ObjectDock, Nexus)**
- Nexus: efek mouse-over/launch/attention/delete (zoom, bounce, swing, spin) dengan semua efek bisa dimatikan; dock menempel di tepi monitor mana pun atau mengambang; auto-hide, dock mengambang bisa menciut jadi ubin kecil; multi-monitor dengan DPI per monitor; thumbnail dokumen; pengelompokan tugas; docklet (jam, daur ulang, CPU/RAM/jaringan) `[sumber: https://winstep.net/nexus.asp]`.
- RocketDock: zoom ikon, auto-hide, skin, docklet; berhenti dikembangkan `[belum terverifikasi]`.
- Command Palette Dock (baru): posisi kiri/atas/kanan/bawah per tampilan, ukuran Default/Compact, material transparan atau akrilik, auto-hide yang menyerah bila taskbar atau aplikasi lain sudah memakai auto-hide di tepi yang sama, "always stay on top" kecuali saat layar penuh, **reservasi ruang lewat AppBar API**, memulihkan posisi saat Explorer restart, tidak bisa di-resize atau di-drag, drag berkas/folder/URL ke dock membuat bookmark pin, mode edit (klik kanan latar → Edit Dock), navigasi keyboard Win+Alt+J, Ctrl+K menu konteks `[sumber: https://learn.microsoft.com/en-us/windows/powertoys/command-palette/dock]`.

### 2.3 Taskbar dan Start bawaan Windows 10 (patokan `[belum terverifikasi]` kecuali tertulis)

Perilaku yang pengguna Windows 10 anggap normal (dari pengetahuan umum, belum diverifikasi lewat sumber primer di sesi ini): hover menampilkan pratinjau berisi judul; klik ikon grup membuka daftar pratinjau; klik jendela di depan meminimalkan; klik tengah membuka instance baru; Shift+klik membuka instance baru; Ctrl+Shift+klik membuka sebagai admin; drag ikon untuk mengurutkan dan drag file ke ikon untuk membukanya; Win+angka; flashing berwarna saat butuh perhatian; badge overlay; progress hijau di tombol; tombol "Show desktop" di ujung kanan (klik, hover = peek); area notifikasi dengan tombol panah ke ikon tersembunyi; jam dengan flyout kalender; tombol Task View; menu Start dengan daftar aplikasi alfabetis, ubin, dan pencarian. Yang terverifikasi: jump list, thumbnail toolbar, overlay icon, progress bar, thumbnail kustom, dan `FlashWindow` (dokumen Microsoft di atas).

### 2.4 macOS sebagai patokan perilaku

Pengaturan Dock macOS (verifikasi `[sumber: https://support.apple.com/guide/mac-help/mchlp1119]`): ukuran, **magnifikasi** (ikon membesar saat pointer lewat, tingkat bisa diatur), posisi kiri/bawah/kanan, efek minimize, aksi klik ganda bilah judul, "minimalkan jendela ke ikon aplikasi", **auto-hide**, **animasi ikon memantul saat aplikasi dibuka**, **indikator titik untuk aplikasi terbuka**, dan bagian aplikasi yang baru dipakai/disarankan di ujung dock. Launchpad (grid ikon layar penuh dengan halaman dan folder) dan Spotlight (pencarian tengah layar) `[belum terverifikasi: halaman Apple tidak terbaca di sandbox]`, patokan yang sudah dipakai UI-SPEC Mashell untuk grid 7 kolom.

