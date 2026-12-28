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

## 3. DAFTAR PERIKSA

Prioritas P1 = standar minimum yang diharapkan pengguna. Status dibaca dari kode (0.1.3).

### Tampilan
- [ ] [BAND-001] P1 | sebagian | Dock mengambang dengan jarak dari tepi layar dan sudut membulat; Command Palette Dock dan Nexus menyediakan beberapa ukuran. Mashell: satu ukuran, perlu margin dan ukuran ikon dikonfigurasi.
- [ ] [BAND-002] P1 | ada | Penanda titik aplikasi berjalan dan penghitung grup (Nexus/macOS/Seelen).
- [ ] [BAND-003] P1 | belum | Penanda "memerlukan perhatian" (flashing) pada ikon: warna atau animasi ringan (taskbar asli, YASB `flashing`).
- [ ] [BAND-004] P2 | belum | Ukuran dock Default vs Compact (Command Palette Dock) atau satu skala ukuran ikon terkonfigurasi.
- [ ] [BAND-005] P2 | belum | Posisi dock/bar lain selain bawah/atas (YASB `edge`, ExplorerPatcher kiri/kanan). v1 cukup satu posisi; simpan nilai posisi di config untuk masa depan.
- [ ] [BAND-006] P3 | belum | Material latar: transparan solid saja (akrilik butuh API tak terdokumentasi, ROADMAP "ditunda"); YASB `backdrop` blur butuh Windows 11, tidak berlaku di 21H2.
- [ ] [BAND-007] P3 | belum | Tombol "Tampilkan desktop" di ujung dock atau bar (taskbar asli, Seelen, ExplorerPatcher).

### Animasi
- [ ] [BAND-008] P2 | belum | Animasi slide atau fade saat auto-hide dengan durasi bisa diatur (YASB: slide 200 ms, fade, none).
- [ ] [BAND-009] P3 | belum | Magnifikasi ikon saat hover (macOS, RocketDock, Nexus). Biaya render software: tidak di v1 `[analisis agent]`.
- [ ] [BAND-010] P3 | belum | Animasi pantul/peluncuran saat membuka aplikasi (macOS, Nexus). Hanya pemanis; wajib berhenti saat selesai agar tak ada timer idle.
- [ ] [BAND-011] P2 | belum | Satu pengaturan global mematikan semua animasi dan menghormati pengaturan animasi Windows `SPI_GETCLIENTAREAANIMATION` `[perlu uji]`.
- [ ] [BAND-012] P2 | belum | Animasi masuk/keluar ikon saat aplikasi dibuka/ditutup, tanpa animasi pada start awal.

### Input (mouse/keyboard/sentuh)
- [ ] [BAND-013] P1 | ada | Klik ikon: buka/aktifkan/siklus jendela (D36).
- [ ] [BAND-014] P1 | belum | Klik ulang pada jendela di depan = minimize (YASB `activate`, taskbar asli); `focus` tidak pernah meminimalkan (untuk drop file).
- [ ] [BAND-015] P1 | belum | Klik kanan: menu jump list + pin/unpin + buka jendela baru + tutup (taskbar asli, Seelen, YASB).
- [ ] [BAND-016] P1 | belum | Tutup jendela bertahap: `WM_CLOSE`, bila macet pesan close lagi, lalu EndTask (YASB `close`).
- [ ] [BAND-017] P2 | belum | Klik tengah = buka instance baru (taskbar asli); opsi tutup (Seelen, Windhawk).
- [ ] [BAND-018] P2 | belum | Shift+klik instance baru, Ctrl+Shift+klik admin (taskbar asli) `[belum terverifikasi]`.
- [ ] [BAND-019] P2 | belum | Drag urut ulang ikon pin; drag berkas ke ikon membuka berkas dengan aplikasi itu; drag berkas ke dock membuat pin (Command Palette Dock: bookmark).
- [ ] [BAND-020] P2 | belum | Navigasi keyboard di dock (Command Palette Dock: Win+Alt+J, panah, Enter/Space, Ctrl+K menu, Esc keluar).
- [ ] [BAND-021] P2 | belum | Win+angka meluncurkan item ke-N (taskbar asli, Seelen). Bentrok dengan Explorer bila taskbar asli masih berjalan.
- [ ] [BAND-022] P2 | ada | Launcher: Alt+Space buka/tutup, Esc tutup, ketik langsung mencari, Enter membuka (PowerToys Run, Flow Launcher).
- [ ] [BAND-023] P2 | belum | Launcher: Ctrl+Shift+Enter buka sebagai admin, Ctrl+Shift+E buka folder, Tab ke tombol konteks (PowerToys Run) `[sumber]`.
- [ ] [BAND-024] P2 | belum | Launcher: abaikan hotkey saat aplikasi layar penuh (PowerToys Run "ignore in full-screen").
- [ ] [BAND-025] P3 | belum | Launcher: pilih monitor tampil (utama/kursor/jendela fokus) (PowerToys Run). Monitor tunggal dulu.
- [ ] [BAND-026] P2 | belum | Peek: pratinjau hover dengan "pudarkan desktop" (YASB `peek`, Aero Peek) `[perlu uji]` pada 19044.

### Cache dan data
- [ ] [BAND-027] P1 | ada | Ikon di cache disk, pembaruan di proses anak (D20); YASB memberi `iconRevision` supaya ikon yang selesai dimuat memperbarui tampilan tanpa me-reload semua.
- [ ] [BAND-028] P2 | belum | Id aplikasi berstrata: AUMID, lalu path (+argumen), lalu hwnd (YASB). Dasar untuk Q18.
- [ ] [BAND-029] P2 | belum | Pin dan urutan di berkas terpisah dari konfigurasi pengguna (YASB: `%LOCALAPPDATA%\YASB\services\taskbar\pins.json` terpisah dari `config.yaml`). Menjawab Q17.
- [ ] [BAND-030] P2 | belum | Berkas konfigurasi di-watch dan dimuat ulang tanpa restart, konfigurasi salah tidak menjatuhkan yang berjalan (YASB). Mashell: cukup muat ulang saat Pengaturan menyimpan.
- [ ] [BAND-031] P2 | sebagian | Log dirotasi (YASB: 1 MB, 5 arsip). Cek `log.rs` Mashell: belum ada rotasi `[perlu uji]`.
- [ ] [BAND-032] P3 | belum | Daftar "terbaru/sering dipakai" di launcher dan dock (macOS "recent apps", Start Windows 10).

### Pengaturan
- [ ] [BAND-033] P1 | belum | Pengaturan terpadu dengan pratinjau langsung (StartAllBack mengelompokkan Desktop/Start/Search/Taskbar). Q21.
- [ ] [BAND-034] P1 | belum | Opsi auto-hide tiga mode + jeda + animasi (YASB `auto_hide` never/always/maximized; Seelen never/always/on-overlap; macOS). Q19.
- [ ] [BAND-035] P2 | belum | `reserve_space` dock opsional (Command Palette Dock memakai AppBar; Mashell dock mengambang tanpa appbar sesuai ARCHITECTURE).
- [ ] [BAND-036] P2 | belum | Opsi "sembunyikan bar saat layar penuh" butuh "selalu di atas" (YASB `hide_on_fullscreen`) dan dipisah dari auto-hide.
- [ ] [BAND-037] P2 | belum | Pengaturan "gabungkan ikon": jangan gabung / gabung (ExplorerPatcher) — Mashell D34 selalu gabung per exe; bahas apakah perlu pilihan.
- [ ] [BAND-038] P3 | belum | Format jam kustom dengan opsi detik (ExplorerPatcher, Windhawk jam kustom).
- [ ] [BAND-039] P2 | belum | Mode aman: tahan tombol (Rainmeter: Ctrl) untuk memulai tanpa konfigurasi bermasalah; Mashell sudah punya `--restore-taskbar`, tambah `--safe`.
- [ ] [BAND-040] P2 | ada | Autostart opt-in (D27) dan pembaruan otomatis (D35) — pembanding: Rainmeter auto update; Open-Shell punya pemeriksa update yang bisa dimatikan.

### Kasus tepi
- [ ] [BAND-041] P1 | belum | Layar penuh: bar/dock sembunyi, tidak menimpa game; ketika keluar, kembali ke atas (Command Palette Dock: "always on top kecuali layar penuh"; YASB `hide_on_fullscreen`).
- [ ] [BAND-042] P1 | belum | Restart Explorer: daftarkan ulang appbar dan topmost (Command Palette Dock memulihkan posisi).
- [ ] [BAND-043] P1 | belum | Auto-hide menyerah bila taskbar atau aplikasi lain sudah memakai auto-hide di tepi yang sama (Command Palette Dock).
- [ ] [BAND-044] P2 | belum | Jendela yang disaring: cloaked, tanpa judul/proses, tidak bisa di-minimize (`strictFiltering` YASB). Ada `window_filter`; periksa `canMinimize`.
- [ ] [BAND-045] P2 | belum | Perubahan resolusi/DPI/monitor dipasang/dicabut: bar/dock dibuat ulang (YASB) atau diposisikan ulang.
- [ ] [BAND-046] P2 | belum | Hanya satu instance (YASB: instance kedua tidak melakukan apa-apa dan log menulis alasannya). Cek Mashell `[perlu uji]`.
- [ ] [BAND-047] P2 | belum | Taskbar Windows disembunyikan tanpa mengubah pengaturan pengguna secara permanen (TaskbarX: portabel, tidak mengubah registri, tutup = berhenti; 7+TT: hanya registri sendiri). D26 sudah mensyaratkan pemulihan.

### Aksesibilitas
- [ ] [BAND-048] P2 | belum | Tooltip nama aplikasi saat hover dan untuk ikon bar (taskbar asli, Seelen).
- [ ] [BAND-049] P3 | belum | Ukuran teks dan kontras mengikuti pengaturan Windows (PowerToys Run: ukuran teks; Windows: kontras tinggi) `[perlu uji]`.
- [ ] [BAND-050] P3 | belum | Layar sentuh: auto-hide dimatikan dan target sentuh lebih besar (Seelen v2.7.0).

### Performa/RAM
- [ ] [BAND-051] P1 | ada | Tanpa timer animasi saat idle; Rainmeter Game Mode menghentikan polling saat game layar penuh. Mashell: hentikan timer bar saat layar penuh `[analisis agent]`.
- [ ] [BAND-052] P2 | belum | Thumbnail berkas di launcher bisa menurunkan kecepatan dan stabilitas (peringatan PowerToys Run): jangan buat thumbnail berkas di v1.
- [ ] [BAND-053] P2 | belum | Pratinjau jendela lewat `DwmRegisterThumbnail` (YASB `WindowThumbnail` dan Seelen) — nol salinan bitmap di RAM; catatan YASB: thumbnail digambar Windows di atas scene sehingga elemen lain di area itu tertutup.
- [ ] [BAND-054] P3 | n/a | Instalasi modular (Open-Shell memilih komponen saat instal) — Mashell satu exe.

### Ketahanan
- [ ] [BAND-055] P1 | belum | Jalur keluar darurat dan pemulihan taskbar/ruang kerja saat crash (Seelen guard, D26, D17).
- [ ] [BAND-056] P2 | n/a | X: menyuntik DLL ke Explorer (Windhawk, 7+TT, ExplorerPatcher, Seelen). Alasan: butuh elevasi, rapuh terhadap build Windows (CHANGELOG ExplorerPatcher), melanggar aturan 3 dan 10.
- [ ] [BAND-057] X | n/a | Tiling window manager (Komorebi, GlazeWM) dan sistem widget/marketplace (Zebar, YASB, Seelen). Alasan: di luar lingkup (AGENTS bagian 8).
- [ ] [BAND-058] X | n/a | Gaya akrilik/blur bar dan dock (YASB `backdrop` butuh Windows 11; akrilik perlu API tak terdokumentasi). Alasan: khusus Windows 11 atau tak terdokumentasi.
- [ ] [BAND-059] P2 | belum | Konflik hotkey: Alt+Space adalah menu sistem jendela di Windows; PowerToys Run dan Flow Launcher memakai hotkey yang sama dan bentrok bila terpasang bersamaan. Beri pesan jelas bila `RegisterHotKey` gagal (ada log; belum UI) `[analisis agent]`.
- [ ] [BAND-060] P2 | belum | Hormati peringatan pintasan tak bekerja di jendela elevated (PowerToys Run): dokumentasikan keterbatasan Alt+Space/Win-hotkey saat jendela admin fokus `[perlu uji]`.

## 4. API dan teknik Windows 10

- **Reservasi ruang (AppBar)**: `SHAppBarMessage` (`shell32.dll`) dengan `ABM_NEW/QUERYPOS/SETPOS/REMOVE` dipakai bar Mashell dan Command Palette Dock; callback `ABN_FULLSCREENAPP`, `ABN_POSCHANGED` ada di RISET-FITUR.md bagian 5 `[sumber: RISET-FITUR.md dan Microsoft Q&A di sana]`.
- **Thumbnail jendela**: `DwmRegisterThumbnail` (Windows Vista+, `dwmapi.dll`), tujuan harus milik proses kita, kedua jendela top-level, unregister dari proses yang sama `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail]`.
- **Taskbar extensions**: `ITaskbarList3` (Windows 7), jump list `ICustomDestinationList` (Windows 7), overlay icon satu per grup `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions]`. Mengonsumsi data dari aplikasi lain memerlukan hook; tidak ada API dokumentasi untuk shell pengganti `[analisis agent]`.
- **Cloaked**: `DWMWA_CLOAKED` (`DWM_CLOAKED_APP/SHELL/INHERITED`), tidak didukung Windows 7 dan sebelumnya `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute]`. `DWMWA_WINDOW_CORNER_PREFERENCE` khusus Windows 11 build 22000 (dilarang).
- **Aero Peek**: `DwmSetWindowAttribute` dengan `DWMWA_DISALLOW_PEEK`/`DWMWA_EXCLUDED_FROM_PEEK` dan fungsi peek tak terdokumentasi `[belum terverifikasi]`.
- **Hotkey**: `RegisterHotKey`; PowerToys memakai hook keyboard terpusat (opsional) agar bekerja di jendela elevated `[sumber: learn.microsoft.com/windows/powertoys/run]`.

## 5. Jebakan dari proyek lain

- ExplorerPatcher: pembaruan build Windows memecahkan taskbar Windows 10 yang ditiru; contoh: taskbar crash saat layar penuh pada build 26220.9343+ (#5191) dan crashloop pada 29634+ (#5128) `[sumber: https://github.com/valinet/ExplorerPatcher/blob/master/CHANGELOG.md]`. Pelajaran: jangan bergantung pada struktur internal Explorer.
- 7+ Taskbar Tweaker: tidak mendukung taskbar Windows 11 dan "mungkin tidak akan pernah" `[sumber: ramensoftware.com]`.
- TaskbarX: Store version tidak bisa menghapus tugas terjadwalnya sendiri, harus dihapus manual di Task Scheduler; dukungan Windows 11 terbatas hingga build 22621.1265 `[sumber: README]`. Pelajaran: autostart harus bisa dimatikan dari aplikasi sendiri (D27).
- Komorebi: lisensi bukan OSS biasa dan menampilkan splash untuk pengguna korporat/MDM `[sumber: README, LICENSE.md]`. Jangan memakai kode darinya.
- YASB: tidak ada lisensi eksplisit di README; periksa sebelum membaca kode lebih jauh `[sumber: README]`.
- Nexus Ultimate: banyak fitur berbayar; versi gratis dibatasi `[sumber: winstep.net]`.
- PowerToys Run: hotkey tidak bekerja di jendela elevated tanpa hook terpusat; kill UWP mengakhiri semua instance `[sumber]`.
- Pencarian isu khusus Seelen ada di `seelen-ui.md`.

## 6. Pertimbangan untuk Mashell

- **Standar minimum (P1)**: ikon pin + berjalan + penanda, klik berganti/minimize, klik kanan jump list/pin, layar penuh, restart Explorer, pemulihan taskbar, auto-hide opsional. Yang belum ada di kode: minimize-on-click (Tahap 3b), klik kanan (3c), auto-hide (3d), ketahanan (3e), pengaturan (Tahap 4).
- **Pembeda yang realistis tanpa menaikkan RAM**: RAM jauh di bawah Seelen, tanpa admin, jalan di Windows 10 LTSC, dock+bar+launcher dalam satu proses, tanpa suntikan DLL. Kelemahan umum produk pembanding yang bisa dimanfaatkan: kerapuhan terhadap pembaruan Windows (mod Explorer), konsumsi RAM webview (Seelen, Zebar), lisensi terbatas (Komorebi, Nexus Ultimate), dan butuh admin.
- **D26 dan hotkey Alt+Space (D18)**: sama dengan PowerToys Run dan Flow Launcher. Jika Andra memasang keduanya bentrok; pertimbangkan kunci hotkey bisa diubah di config.
- **D37**: pola opt-in Komorebi cocok sebagai pembenaran.
- **Q18**: id berstrata YASB (AUMID lalu path lalu hwnd) adalah rancangan yang sudah terbukti di proyek lain.
- **Q19**: pola Command Palette Dock (auto-hide menyerah bila tepi yang sama dipakai taskbar auto-hide) menyangkut D26 (taskbar disembunyikan): bila taskbar disembunyikan oleh Mashell, aturan itu tidak berlaku, tapi bila gagal menyembunyikan, dock harus tahu.
- **Q23 (launcher)**: PowerToys Run membersihkan kueri saat dibuka (opsi); kebiasaan Spotlight/Run: selalu mulai bersih. Tampilan awal "pin" lalu "All apps" mirip Start Windows 10 (ubin) dan Launchpad.
- **Anggaran RAM**: Command Palette Dock, Flow Launcher (.NET), YASB (Python+Qt), Zebar (webview) semuanya memakai runtime besar; tidak ada angka RAM yang saya klaim di dokumen ini (tidak ada sumber yang saya buka memuat angka).

## 7. Usul pertanyaan terbuka untuk Andra

- **Ikon "memerlukan perhatian"**: tampil sebagai warna latar/ikon berkedip, atau tidak diperlukan dulu?
- **Hotkey launcher**: tetap Alt+Space (bentrok dengan PowerToys Run/Flow Launcher bila terpasang) atau bisa diubah di config?
- **Pratinjau hover**: pilihan thumbnail DWM atau hanya tooltip judul.
- **Gabung ikon**: selalu per exe (D34), atau opsi "jangan gabung" seperti taskbar Windows 10?
- **Peek (pudarkan desktop)** saat hover pratinjau: perlu atau dilewatkan?
- **Mode aman** (`--safe` atau tahan Ctrl saat start): perlu?

## 8. Sumber (diakses 27 Des 2026)

- Kode/repo: pencarian REST GitHub (stars/pushed_at/license) untuk rainmeter/rainmeter, amnweb/yasb, glzr-io/zebar, LGUG2Z/komorebi, glzr-io/glazewm, ramensoftware/windhawk, valinet/ExplorerPatcher, Flow-Launcher/Flow.Launcher, microsoft/PowerToys; clone dangkal ke /tmp: https://github.com/amnweb/yasb (docs/Configuration.md, Widgets.md, services/(Service)-Taskbar.md, Troubleshooting.md, Getting-Started.md), https://github.com/glzr-io/zebar (README, packages/client-api), https://github.com/glzr-io/glazewm (README), https://github.com/LGUG2Z/komorebi (README, LICENSE.md, komorebi-bar), https://github.com/ramensoftware/windhawk (README), https://github.com/valinet/ExplorerPatcher (README, CHANGELOG.md)
- Resmi: https://rainmeter.net/release-4-5-0 ; https://winstep.net/nexus.asp ; https://learn.microsoft.com/en-us/windows/powertoys/run ; https://learn.microsoft.com/en-us/windows/powertoys/command-palette/overview ; https://learn.microsoft.com/en-us/windows/powertoys/command-palette/dock ; https://support.apple.com/guide/mac-help/mchlp1119 ; https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions ; https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail ; https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute
- Komunitas/pers: https://github.com/creeper-0910/ExplorerPatcher-jp/wiki/All-features ; https://cdn.jsdelivr.net/gh/chrisand1998/taskbarx@master/README.md ; https://ramensoftware.com/7-taskbar-tweaker/comment-page-6 ; https://windowsreport.com/startallback-review/ ; https://raw.githubusercontent.com/Flow-Launcher/Flow.Launcher/dev/README.md ; https://github.com/Open-Shell/Open-Shell-Menu/wiki/FAQ ; https://www.morningstar.com/news/pr-newswire/20261209de15962/stardock-releases-start11-v3
- Tidak terbuka (ditandai `[belum terverifikasi]`): halaman RocketDock/ObjectDock (Wikipedia, Neowin diblokir/tak terbaca), taskbar dan Start Windows 10 (halaman Microsoft Support), Launchpad dan Spotlight (Apple).
