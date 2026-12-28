# Dock — Riset Mashell

Dibuat 27 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D6, D9, D20, D26, D34, D36, D37, Q17, Q18, Q19, Q20, Q21, Tahap 3b–3e

Berkas kembaran: `dock-pratinjau-thumbnail.md` (awalan THUMB) dan `dock-menu-jumplist-lencana.md` (awalan MENU). Berkas ini (awalan DOCK) mencakup perilaku inti dock.

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

Dock yang sekarang (`src/dock.rs`, `src/dock_model.rs`, `ui/dock.slint`) sudah memegang inti: pin dari `config.toml`, pengelompokan per exe, penghitung, titik berjalan/aktif, klik berulang berganti jendela, Recycle Bin, pembaruan berbasis peristiwa dengan debounce. Yang paling sering dianggap kurang oleh pengguna produk sejenis, dan belum ada: tooltip, ikon untuk aplikasi non-pin, klik kanan, seret-urut ulang, indikator "butuh perhatian", dan perilaku di layar penuh. Temuan terpenting riset ini: (1) semua aplikasi UWP akan menyatu dalam satu slot "ApplicationFrameHost" karena slot dikunci per exe; (2) `ShowWindow` dari proses non-admin gagal pada jendela elevated, jadi rencana "klik ulang = minimize" dan `activate()` perlu memakai `WM_SYSCOMMAND`; (3) dock yang topmost akan menutupi video/game layar penuh kecuali ada deteksi; (4) overlay/lencana dari aplikasi lain tidak bisa diterima tanpa menyuntikkan kode ke Explorer. Daftar periksa di bagian 3 dipakai sebagai acuan sebelum mengerjakan Tahap 3b–3e.

## 2. Peta perilaku standar

### 2.1 Penyaringan jendela yang pantas tampil

Aturan taskbar Windows tidak didokumentasikan resmi. Penyusun shell pihak ketiga menirunya, dan tiga sumber kode dibandingkan di sini.

- Aturan Alt+Tab yang diterangkan Microsoft: jendela dengan `WS_EX_TOOLWINDOW` dianggap tidak terlihat, `WS_EX_APPWINDOW` dianggap tanpa owner. Penulisnya sendiri menyebut algoritma itu detail implementasi yang bisa berubah, bukan kontrak. Catatan: halaman Old New Thing 2007 yang saya baca membahas Alt+Tab, bukan taskbar. Aturan taskbar sama mirip tapi tidak identik. [sumber: https://devblogs.microsoft.com/oldnewthing/20071008-00/?p=24863] **[analisis agent]** untuk anggapan "taskbar kurang lebih sama".
- `IsWindowVisible` saja tidak cukup. Jendela di desktop virtual lain, sebagian komponen shell, dan sebagian aplikasi UWP tetap terlihat menurut `IsWindowVisible`. Perlu cek `DWMWA_CLOAKED` juga. [sumber: https://devblogs.microsoft.com/oldnewthing/20200302-00/?p=103507]
- ManagedShell (dipakai RetroBar dan Cairo, MIT): jendela boleh masuk taskbar bila terlihat, owner kosong atau `WS_EX_APPWINDOW`, bukan `WS_EX_NOACTIVATE` kecuali `WS_EX_APPWINDOW`, bukan tool window, dan tidak punya properti jendela `ITaskList_Deleted` (diisi saat aplikasi memanggil `ITaskbarList::DeleteTab`). Jendela cloaked ditolak. Kelas `ApplicationFrameWindow`, `Windows.UI.Core.CoreWindow`, `StartMenuSizingFrame`, `Shell_LightDismissOverlay` yang TIDAK ber-`WS_EX_WINDOWEDGE` dianggap jendela shell imersif dan disembunyikan. [sumber: https://github.com/cairoshell/ManagedShell/blob/master/src/ManagedShell.WindowsTasks/ApplicationWindow.cs, dibaca dari klon dangkal]
- Seelen UI (GPL, hanya dicatat perilakunya): menolak jendela anak/owned/tool window/`WS_EX_NOACTIVATE` bila tanpa `WS_EX_APPWINDOW`; menolak yang cloaked kecuali cloak buatannya sendiri; menolak yang tab-nya dihapus lewat `ITaskbarList::DeleteTab`; menolak kelas `Windows.Internal.Shell.TabProxyWindow` (tab Edge yang terikat explorer.exe); menolak proses yang tidak bisa dibuka dengan hak terbatas dan proses yang "frozen"; untuk jendela bingkai UWP, mencari jendela `Windows.UI.Core.CoreWindow` pembuatnya dan membuang bila tidak ketemu. Pengecualian: prompt UAC (consent.exe, berjalan sebagai SYSTEM) tetap dianggap jendela yang layak. [sumber: kode `src/background/platform/window/windows/interactable.rs` di https://github.com/eythaann/seelen-ui, klon dangkal 27 Des 2026]
- Riwayat bug Seelen terkait: suspended process (mis. Settings) tampil di dock (1.10.0); jendela tidak bisa dikelola (elevated) tampil (2.0.0); JetBrains tidak tampil (#962); jendela hantu "input experience" tampil (#636); jendela tepi tak terlihat (#934). [sumber: https://github.com/eythaann/seelen-ui/blob/master/changelog.md]
- **[analisis agent]** Syarat "punya judul" di `is_app_window` adalah heuristik buatan sendiri. Taskbar Windows tidak mensyaratkan judul. Jendela yang judulnya kosong sesaat saat start (beberapa aplikasi) akan muncul terlambat, ditangkap `EVENT_OBJECT_NAMECHANGE`. Pertahankan, tapi catat sebagai keputusan sadar.

### 2.2 UWP dan ApplicationFrameHost

- Jendela aplikasi UWP dimiliki proses `ApplicationFrameHost.exe` (bingkai), isinya `Windows.UI.Core.CoreWindow` dari proses aplikasinya. Seelen dan ManagedShell sama-sama memperlakukan keduanya khusus (lihat 2.1). **[analisis agent]** akibat untuk `dock_model.rs`: `exe_of(pid)` pada jendela bingkai mengembalikan `ApplicationFrameHost.exe`, sehingga Settings, Kalkulator, dan aplikasi UWP lain menyatu di satu slot bernama "ApplicationFrameHost". Perlu kunci AUMID (Q18) atau nama dari jendela CoreWindow.
- Aplikasi UWP yang ditangguhkan (suspended) tetap punya jendela bingkai tetapi di-cloak, jadi aturan cloaked sudah menyaringnya. Pengecualian: "UWP shell windows that are not cloaked" yang harus disaring lewat kelas (ManagedShell). **[perlu uji]** di LTSC 21H2: LTSC tidak membawa Store, tapi Settings, Kalkulator (bila ada), dan Start tetap UWP.
- Ikon UWP: proses utama tidak boleh memuat ikon lewat ekstensi shell (D20). `WM_GETICON` dari jendela bingkai memberi ikon aplikasi UWP bila aplikasi mengaturnya **[perlu uji]**.

### 2.3 AUMID dan aturan pengelompokan

- Taskbar mengelompokkan jendela yang AppUserModelID-nya sama. AUMID bisa eksplisit di proses, jendela, atau shortcut. Bila tidak ada, Windows memakai heuristik dan aplikasi tidak bisa membaca ID implisit itu. Properti jendela mengalahkan properti proses. [sumber: https://learn.microsoft.com/en-us/windows/win32/shell/appids]
- Pin dan daftar MFU Start bergantung pada `System.AppUserModel.ID` di shortcut. `System.AppUserModel.PreventPinning` pada jendela berarti aplikasi minta tidak boleh di-pin (harus dihormati di menu "Pin to dock"). [sumber: halaman appids di atas]
- Host app: exe seperti `Rundll32`, `Dllhost` diperlakukan sebagai host, tiap instance entitas sendiri. [sumber: halaman appids di atas] **[analisis agent]** pengelompokan per exe milik D34 salah untuk host seperti ini dan untuk PWA Chrome. Alasan AUMID (Q18) kuat.
- Chrome memberi AUMID berbeda pada jendela browser dan jendela aplikasi (PWA), sudah dicatat di `RISET-FITUR.md` bagian 2. Seelen 2.0.0 sudah memisahkan PWA dari browser. [sumber: changelog Seelen di atas]
- Aturan pengelompokan taskbar Windows 10 yang dilihat pengguna: tiga mode, simpan di `TaskbarGlomLevel` (0 selalu gabung, 1 gabung bila penuh, 2 jangan gabung). [sumber: https://www.tenforums.com/tutorials/25732-always-sometimes-never-combine-taskbar-buttons-windows-10-a.html, komunitas] Dock gaya macOS hanya punya mode "selalu gabung". Seelen punya opsi memisahkan jendela jadi item sendiri-sendiri. **[analisis agent]** untuk Mashell cukup "selalu gabung" (D34).
- AUMID untuk non-UWP yang punya shortcut Start Menu bisa dipakai membuka ulang lewat `shell:AppsFolder\<AUMID>`; Seelen melakukannya untuk aplikasi ber-AUMID di property store. [sumber: kode `snapshot.rs` Seelen]

### 2.4 Urutan slot dan penyimpanan pin

- Taskbar Windows: pin di kiri, urutan bisa diseret pengguna, aplikasi berjalan yang tidak di-pin di kanan pin. Hanya pengguna yang boleh mem-pin; pemrograman pin ditolak untuk aplikasi biasa. [sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions]
- Pin taskbar Windows 10 disimpan sebagai berkas `.lnk` di `%AppData%\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar` dan kunci registri `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband` (nilai biner `Favorites` dan `FavoritesResolve`). Isi biner tidak didokumentasikan di sumber yang saya baca. [sumber: https://www.winhelponline.com/blog/backup-pinned-taskbar-shortcuts-restore/, komunitas] **[belum terverifikasi]** format biner `Favorites` (diketahui secara umum berisi urutan item, tapi tidak ada sumber primer). **[analisis agent]** impor sekali pakai cukup membaca `.lnk` di folder itu (urutan bisa diambil dari tanggal berkas bila `Favorites` tidak diurai) dan memakai Win32 `IShellLink`.
- Seelen 2.8.3 memuat pin taskbar bawaan Windows untuk pengguna baru. [sumber: changelog Seelen]
- Seelen menyimpan statusnya sendiri, bukan registri Windows (contoh: ikon tray 2.8.12). Pola yang sehat untuk Mashell: berkas milik sendiri (Q17).
- Slot non-pin: urutan tetap (D34) sesuai kebiasaan taskbar, kemunculan baru di akhir. Seelen pernah punya bug "urutan tidak konsisten" (2.4-an) dan mengurutkan menurut urutan aktivasi di 1.x. Pilihan D34 aman.

### 2.5 Interaksi pointer

Taskbar Windows 10 (sumber resmi Microsoft untuk papan kunci): Win+angka membuka atau mengalihkan ke aplikasi pin di posisi itu; Win+Shift+angka membuka instance baru; Ctrl+Win+angka ke jendela terakhir aktif; Ctrl+Win+Shift+angka membuka instance admin; Alt+Win+angka membuka jump list; Win+T berputar di antara aplikasi taskbar. Klik: Shift+klik membuka instance lain, Ctrl+klik berputar di antara jendela grup, Ctrl+Shift+klik membuka sebagai administrator, Shift+klik-kanan menampilkan menu jendela. [sumber: https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec] Klik tengah membuka instance baru. [sumber: https://winaero.com/all-ways-to-open-a-new-instance-of-the-running-app-in-windows-10, komunitas] **Konflik sumber**: sebuah situs tips menyebut Ctrl+klik = admin; sumber resmi Microsoft menyebut Ctrl+klik = berputar di grup dan Ctrl+Shift+klik = admin. Pakai versi Microsoft.

Seelen: Ctrl+klik berputar di item banyak jendela, klik biasa juga berputar bila pratinjau dimatikan (2.8.13), klik tengah menutup jendela dari pratinjau (2.4.6) dan klik tengah di item dapat dikustomisasi (2.5.9), kill proses dari menu (2.0.13), kunci item (2.2.0), buka jendela baru di menu (2.1.0). [sumber: changelog Seelen]

Klik ulang = minimize: bukan perilaku default semua dock. Taskbar Windows 10 meminimalkan jendela tunggal yang aktif bila diklik. Seelen pernah punya bug "dock stuck setelah minimize via klik" (2.6.6).

### 2.6 Seret dan lepas

- Menyeret berkas ke tombol taskbar tidak menjatuhkannya langsung ke aplikasi targetnya; menahan di atas tombol (sambil tombol mouse masih ditekan) akan membuka jendela itu setelah jeda sehingga berkas bisa dijatuhkan di dalamnya. Alasan Microsoft: tidak ada fungsi untuk meminta drop target jendela lain. [sumber: https://devblogs.microsoft.com/oldnewthing/20041124-00/?p=37213] Jadi "seret berkas ke ikon = buka dengan aplikasi itu" bukan perilaku bawaan taskbar untuk jendela berjalan, tapi untuk pin yang belum berjalan taskbar Windows 10 memang membukanya dengan berkas itu (lewat IDropTarget milik shortcut) **[belum terverifikasi]**. Dock gaya RocketDock/macOS melakukannya.
- Seelen: menjatuhkan berkas/aplikasi/folder ke dock untuk mem-pin (2.0.0). Perbaikan "drag dan sorting" di 2.8.0, dan dock/topbar tidak boleh bersembunyi saat item di-drag (2.8.0). [sumber: changelog Seelen]
- **[analisis agent]** jebakan: dock Mashell `no_activate` + tool window. Seret-lepas OLE ke jendela Slint/winit butuh `OleInitialize` di thread UI (winit melakukannya sendiri untuk dukungan drop berkas) dan `RegisterDragDrop` pada HWND dock. **[perlu uji]** apakah winit/Slint mengekspos berkas yang dijatuhkan sebagai peristiwa (di versi winit terbaru ada `DroppedFile`, tapi Slint belum tentu meneruskannya).

### 2.7 Indikator berjalan, fokus, dan "butuh perhatian"

- Windows: jendela yang butuh perhatian memanggil `FlashWindowEx`; shell mengirim `HSHELL_FLASH` ke jendela shell hook dan tombol taskbar berkedip. Windows tidak membiarkan aplikasi merebut foreground saat pengguna bekerja di jendela lain, ia hanya mengedipkan tombol taskbar. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow dan https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-flashwindowex]
- `RegisterShellHookWindow` mengirim `HSHELL_WINDOWCREATED`, `DESTROYED`, `ACTIVATED`, `RUDEAPPACTIVATED`, `WINDOWREPLACING`, `WINDOWREPLACED`, `FLASH`, `REDRAW`, `MONITORCHANGED`, `GETMINRECT`, `ENDTASK`, `APPCOMMAND`, dan lainnya. Pesan didaftarkan lewat `RegisterWindowMessage("SHELLHOOK")`. Dokumentasi menyebut fungsi ini tidak ditujukan untuk umum dan bisa berubah. Hanya pesan untuk jendela shell pada desktop itu yang diterima. [sumber: https://learn.microsoft.com/en-us/windows/desktop/api/winuser/nf-winuser-registershellhookwindow]
- ManagedShell: `HSHELL_FLASH` menandai jendela berkedip kecuali sedang aktif; `HSHELL_REDRAW` menghapus tanda kedip; `HSHELL_RUDEAPPACTIVATED` diperlakukan sama dengan `WINDOWACTIVATED`; `HSHELL_WINDOWREPLACING/REPLACED` mengganti HWND (kehilangan keadaan seperti overlay); nilai tak terdokumentasi `FULLSCREENENTER/EXIT` (53/54) tersedia untuk deteksi layar penuh; `GETMINRECT` boleh dijawab agar animasi minimize Windows menuju ikon dock. [sumber: https://github.com/cairoshell/ManagedShell/blob/master/src/ManagedShell.WindowsTasks/TasksService.cs, klon dangkal]
- Seelen 2.8.13 membuat ikon tray yang berkedip tampil berkedip di toolbar. Prompt UAC dari latar sekarang jadi item dock (#1980). [sumber: changelog Seelen]
- **[analisis agent]** `SetWinEventHook` Mashell sudah menangkap fokus, create/destroy/show/hide, nama, cloak. Tidak ada peristiwa WinEvent untuk "flash". `HSHELL_FLASH` hanya lewat shell hook (butuh jendela tersembunyi di UI thread + `RegisterShellHookWindow`) atau dengan membaca keadaan flash lewat polling (tidak ada API membaca). Jadi indikator perhatian hampir pasti membutuhkan shell hook window baru. Ongkos RAM kecil (satu HWND message-only).

### 2.8 Animasi dan biayanya pada renderer software

- macOS Dock: ukuran, magnifikasi, posisi (kiri/bawah/kanan), efek minimize, animasi pantul saat membuka aplikasi, auto-hide, indikator titik, aplikasi terbaru. [sumber: https://support.apple.com/en-me/guide/mac-help/mchlp1119] Itulah patokan "pengguna dock" untuk pemanis. 
- Slint 1.19 (dipakai) menghormati pengaturan "kurangi gerak" Windows untuk animasi, dan jendela tidak lagi digambar terus-menerus saat jendela lain beranimasi. Changelog 1.19.0 menyebut "Windows no longer redraw continuously while another window animates (#13795)" dan perbaikan partial repaint dengan software renderer setelah perubahan skala (#13568). [sumber: https://github.com/slint-ui/slint/blob/master/CHANGELOG.md, diunduh dari raw.githubusercontent.com 27 Des 2026]
- Software renderer Slint mendukung partial rendering; animasi sebagai transisi singkat (100–250 ms) hanya menggambar area yang berubah. Animasi kontinu (pantul berulang, magnifikasi mengikuti kursor tiap frame) memaksa penggambaran ulang berulang di CPU. **[analisis agent]** magnifikasi gaya macOS: tiap frame mengubah ukuran gambar ikon (ikon 32 px diskalakan di CPU dengan interpolasi) dan memindahkan semua ikon tetangga, itu menggambar ulang sekitar seluruh pil per frame. **[perlu uji]** ukur CPU sebelum memutuskan. Bertentangan dengan prinsip ARCHITECTURE "tidak ada animasi yang berjalan terus saat idle" bila tidak dibatasi hanya saat kursor di atas dock.
- Pantulan saat membuka (bounce): hanya selama beberapa detik sampai jendela baru muncul, mudah dibatasi waktu; **[analisis agent]** P3.

### 2.9 Auto-hide

Sudah dirinci di `RISET-FITUR.md` bagian 5 (tiga mode, jebakan Seelen). Tambahan dari changelog Seelen: auto-hide dimatikan di layar sentuh (2.7.0, juga aturan "sentuh"), hitbox salah pada DPI tinggi (#2.4-an "dock and toolbar edge triggering on high DPI displays"), opsi tunda tampil dan sembunyi (setting delay), opsi "tampilkan saat Start/desktop punya fokus" pada mode overlap (2.8.13, #2048), dan "dock dan toolbar tidak muncul saat Apps Menu terbuka". [sumber: changelog Seelen] Seelen juga menyimpan keadaan auto-hide awal taskbar asli dan memulihkan sebagai keadaan awal (1.10.4), sejalan dengan D26.

### 2.10 Multi-monitor dan DPI

- Per-Monitor V2 butuh Windows 10 1703; LTSC 21H2 memenuhi. Mode unaware dibitmap-stretch (buram), system-aware buram di monitor lain. PMv2 mengirim `WM_DPICHANGED` ke jendela tingkat atas dan anak; aplikasi harus mengatur ulang ukuran ke persegi yang disarankan. [sumber: https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows]
- Seelen: opsi menampilkan hanya jendela pada monitor pemilik dock (1.x), "On Monitor", "On Workspace" (2.8.12). Ada bug item ganda sesaat di multi-monitor. [sumber: changelog Seelen]
- Kode saat ini memakai `SM_CXSCREEN/SM_CYSCREEN` (monitor utama, piksel fisik) dan menaruh dock di tengah bawah. Multi-monitor ditunda di ROADMAP. **[perlu uji]** bahwa manifest proses menandai PMv2; kalau tidak, `GetSystemMetrics` mengembalikan nilai terskala virtual dan dock bergeser. Slint/winit memakai manifest bawaan crate? Periksa `build.rs`/`winresource` (D29).

### 2.11 Recycle Bin

- Ikon sistem: `SHGetStockIconInfo` tersedia sejak Windows Vista; halaman Microsoft tidak mendaftar anggota `SHSTOCKICONID` jadi `SIID_RECYCLER`/`SIID_RECYCLERFULL` tidak terkonfirmasi dari halaman itu **[belum terverifikasi]**. D36 sudah memutuskan menggambar sendiri. Ini aman, tapi bin kustom pengguna (ikon dari Personalization → Desktop icons) tidak ikut.
- Kosongkan: `SHEmptyRecycleBinW` dengan flag `SHERB_NOCONFIRMATION`, `SHERB_NOPROGRESSUI`, `SHERB_NOSOUND`; path kosong berarti semua drive. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw] Menu konteks bawaan Recycle Bin dibahas di berkas MENU.
- Realtime: lihat `RISET-FITUR.md` bagian 4. Seelen menambahkan modul tempat sampah dock di 2.5.7. [sumber: changelog Seelen]

### 2.12 Urutan z dan taskbar Windows

- Dock Mashell topmost tanpa appbar (ARCHITECTURE). Setelah aplikasi WinUI 3 dibuka, jendela topmost Seelen berada di belakang jendela lain karena bug Windows App SDK; Seelen menaikkannya otomatis (2.8.12, #2020). Setelah keluar layar penuh, toolbar/dock juga sering tidak lagi di atas (2.x, 2.7.0). [sumber: changelog Seelen]
- Menyembunyikan taskbar asli: Seelen 2.8.11 memperbaiki Explorer yang crash di Windows 10 karena taskbar disembunyikan dalam loop tak berujung. Seelen juga memasang kode di dalam `explorer.exe` (subclass `Shell_TrayWnd`) agar taskbar tidak sempat tampil, dan melepasnya otomatis bila prosesnya mati. [sumber: kode `hook_dll/src/taskbar_guard.rs` Seelen, changelog 2.8.11] **[analisis agent]** D26 Mashell memakai `SW_HIDE` + auto-hide tanpa injeksi. Itu menghindari hak admin tapi taskbar bisa muncul lagi saat hover tepi bawah atau window alert (yang justru menumpuk di bawah dock). Catat di uji D26.

## 3. DAFTAR PERIKSA

Format: `- [ ] [KODE-nnn] Prioritas | status-di-kode | deskripsi`. P1 = standar semua produk, P2 = umum, P3 = pemanis, X = sengaja tidak dikerjakan.

### Tampilan

- [ ] [DOCK-001] P1 | sebagian | Ikon untuk SEMUA slot, bukan hanya pin. Sekarang aplikasi non-pin tampil dengan huruf awal karena ikon hanya dibuat untuk pin (`pins.cache`). Sumber ikon murah tanpa ekstensi shell: `WM_GETICON` (`ICON_BIG`, fallback `GetClassLongPtrW(GCLP_HICON)`), dengan `SendMessageTimeout` agar tidak menggantung. [perlu uji] RAM dan jendela UWP.
- [ ] [DOCK-002] P1 | belum | Tooltip nama aplikasi saat hover dengan jeda (sekitar 400 ms sebagai titik awal, sama dengan `ExtendedUIHoverTime` bawaan taskbar), hilang saat klik/menjauh. `DockItem.name` sudah ada tapi tidak ditampilkan. Tooltip harus muncul di atas dock (jendela sendiri bila `PopupWindow` Slint terpotong, lihat berkas MENU).
- [ ] [DOCK-003] P1 | ada | Titik berjalan (abu) dan titik aktif (ungu) di bawah ikon.
- [ ] [DOCK-004] P1 | belum | Penanda "butuh perhatian" (kedip ikon/titik oranye) dari `HSHELL_FLASH`/`FlashWindowEx`, dihapus saat jendela diaktifkan (`HSHELL_REDRAW`/fokus). Butuh `RegisterShellHookWindow` di UI thread.
- [ ] [DOCK-005] P2 | ada | Penghitung jendela di pojok ikon bila lebih dari satu.
- [ ] [DOCK-006] P2 | belum | Pemisah tipis antara pin dan non-pin (dan sebelum Recycle Bin) supaya pengguna tahu batas "pin" vs "terbuka sesaat".
- [ ] [DOCK-007] P2 | sebagian | Pil transparan sudah ada (`#1a1a1ad9`). Tambah border tipis 1 px dan bayangan lembut agar terbaca di latar terang/gelap. Bayangan `drop-shadow` di software renderer memakan CPU saat menggambar ulang, hitung sekali dan cache. Tanpa blur akrilik (di luar v1, ARCHITECTURE).
- [ ] [DOCK-008] P2 | belum | Pengaturan ukuran ikon dan margin pil (sekarang konstanta `CELL_W`, `DOCK_H`, `MARGIN_BOTTOM` di `dock.rs` dan angka keras di `dock.slint`: dua tempat harus sinkron). Skala ikon 32 px dan ikon pin 256 px→32 px: cache perlu ukuran kedua bila ukuran dock bisa diatur.
- [ ] [DOCK-009] P2 | belum | Nama slot non-pin memakai deskripsi file (FileDescription) bukan nama exe mentah (`chrome` → `Google Chrome`), untuk tooltip dan menu. Murah bila dibaca sekali di proses anak.
- [ ] [DOCK-010] P3 | belum | Label teks judul jendela di samping ikon (Seelen "open window label"), opsional, nonaktif bawaan.
- [ ] [DOCK-011] P3 | belum | Posisi dock kiri/kanan/atas. Bawaan bawah. Menambah banyak kasus tepi (orientasi layout, tooltip, auto-hide). [analisis agent] tunda.
- [ ] [DOCK-012] X | n/a | Blur akrilik di belakang pil: API tak terdokumentasi, ditunda di ARCHITECTURE, dan butuh GPU/DWM. Di luar lingkup.

### Animasi

- [ ] [DOCK-013] P2 | belum | Transisi hover 100–150 ms pada latar sel dan tombol (`animate background`). Slint mengerjakannya per frame hanya selama transisi, lalu berhenti. Hormati "kurangi gerak" Windows (otomatis di Slint 1.19 untuk animasi Slint).
- [ ] [DOCK-014] P2 | belum | Animasi muncul/sembunyi saat auto-hide: geser vertikal + fade 150–250 ms, timer berhenti sesudahnya. Jangan membuat timer animasi permanen (ARCHITECTURE prinsip 2).
- [ ] [DOCK-015] P3 | belum | Animasi masuk/keluar slot (ikon baru memuai, ikon tutup menyusut) dan pergeseran halus saat urutan berubah. Pada software renderer, uji dulu biaya per frame.
- [ ] [DOCK-016] P3 | belum | Pantulan ikon saat meluncurkan pin yang belum berjalan, berhenti saat jendela muncul atau setelah batas waktu (mis. 10 detik, agar tidak memantul selamanya bila aplikasi gagal).
- [ ] [DOCK-017] X | n/a | Magnifikasi gaya macOS (ikon membesar mengikuti kursor): menggambar ulang hampir seluruh pil tiap frame dengan penskalaan CPU. Bertentangan dengan anggaran CPU/RAM dan prinsip "idle nol". Boleh ditinjau ulang bila hasil ukur menunjukkan murah. [perlu uji]
- [ ] [DOCK-018] X | n/a | Efek "genie/scale" saat minimize ke dock lewat `HSHELL_GETMINRECT` hanya mengarahkan animasi minimize bawaan Windows ke posisi ikon (tanpa render sendiri). Ini P3, bukan X: jawab `GETMINRECT` dengan persegi ikon agar animasi Windows menuju ke dock. Butuh shell hook window (sama dengan DOCK-004) dan hasil mengembalikan nilai 1. [sumber: ManagedShell] [perlu uji] bahwa Windows 10 mengirimnya ke shell hook non-Explorer.

### Input (mouse, keyboard, sentuh)

- [ ] [DOCK-019] P1 | ada | Klik kiri: buka pin yang belum berjalan, aktifkan jendela, klik berulang berganti jendela melingkar (D36).
- [ ] [DOCK-020] P1 | belum | Klik ulang pada aplikasi satu jendela yang sedang di depan = minimize (3b). JEBAKAN: `ShowWindow(SW_MINIMIZE)` gagal pada jendela proses elevated (UIPI). Explorer memakai `PostMessage(WM_SYSCOMMAND, SC_MINIMIZE)`. `activate()` sekarang memakai `ShowWindow(SW_RESTORE)` untuk jendela minimized; sama rapuhnya, ganti dengan `SC_RESTORE`. [sumber: https://devblogs.microsoft.com/oldnewthing/20120924-00/?p=6523] [perlu uji] di Windows dengan Task Manager elevated.
- [ ] [DOCK-021] P1 | belum | Klik kanan membuka menu (rinci di berkas MENU). Ini yang paling dicari pengguna setelah klik kiri.
- [ ] [DOCK-022] P2 | belum | Klik tengah = jendela/instance baru (perilaku taskbar Windows), bisa diubah di pengaturan (Seelen: opsi aksi klik tengah). Pada slot berjalan pakai Shift+klik sebagai ganti bila klik tengah dipakai menutup.
- [ ] [DOCK-023] P2 | belum | Shift+klik = instance baru. Ctrl+klik = berputar di jendela slot (pola Microsoft). Ctrl+Shift+klik = jalankan sebagai administrator (`ShellExecuteW` verb `runas`, memunculkan UAC). Konflik sumber soal Ctrl+klik sudah diselesaikan: ikuti dokumentasi Microsoft.
- [ ] [DOCK-024] P1 | belum | Seret untuk mengurutkan ulang slot pin (dan non-pin bila aman). Penting: dock/bar tidak boleh bersembunyi saat item sedang diseret (Seelen 2.8.0). Simpan urutan ke berkas pin (Q17). Butuh penanganan `pointer-event` Slint (`TouchArea`), ambang jarak seret (mis. 4 px) agar klik biasa tidak jadi seret, ambang `SM_CXDRAG`.
- [ ] [DOCK-025] P2 | belum | Seret berkas ke ikon: pin belum berjalan dibuka dengan berkas itu sebagai argumen; slot berjalan: tahan di atasnya sampai jendela naik (meniru taskbar). Butuh `RegisterDragDrop` + `IDropTarget` pada HWND dock. [perlu uji] bahwa Slint/winit tidak merebut `RegisterDragDrop` dan apakah `OleInitialize` sudah dipanggil winit.
- [ ] [DOCK-026] P3 | belum | Seret berkas/aplikasi dari luar ke ruang kosong dock untuk mem-pin (Seelen 2.0.0).
- [ ] [DOCK-027] P2 | belum | Pintasan Win+angka. JEBAKAN: dokumentasi `RegisterHotKey` menyatakan kombinasi dengan tombol Windows dicadangkan untuk OS, dan Explorer sudah memakai Win+angka untuk taskbar aslinya (yang kita sembunyikan, D26). Pilihan: pakai kombinasi lain (mis. Alt+angka, `config.toml`), atau hook keyboard tingkat rendah (`WH_KEYBOARD_LL`, berbiaya RAM kecil tapi menambah risiko dan antivirus). [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey] [perlu uji] apakah `RegisterHotKey(MOD_WIN|'1')` berhasil di LTSC 21H2 saat taskbar disembunyikan.
- [ ] [DOCK-028] P2 | belum | Tombol "Tampilkan Desktop" di ujung kanan dock. `IShellDispatch4::ToggleDesktop` (Windows XP ke atas) sama efeknya dengan tombol taskbar; panggil lewat COM `Shell.Application` (late binding `IDispatch`, tambah COM init). Alternatif tanpa COM: simulasikan Win+D (`SendInput`) yang bisa gagal saat modifier tertahan. [sumber: https://learn.microsoft.com/en-us/windows/win32/shell/ishelldispatch4-toggledesktop] [perlu uji] di Windows 10 LTSC saat taskbar disembunyikan. Seelen punya modul toggle desktop (2.5.0).
- [ ] [DOCK-029] P2 | belum | Navigasi keyboard ke dock: pintasan untuk memberi fokus (Win+T dicadangkan OS), panah kiri/kanan antar ikon, Enter = klik, Menu/Shift+F10 = klik kanan. Dock sekarang `no_activate` sehingga tak pernah menerima fokus keyboard; perlu mode "fokus sementara" (`WS_EX_NOACTIVATE` dilepas sementara).
- [ ] [DOCK-030] P3 | belum | Sentuh: target sentuh minimal sekitar 40–44 px (sel sekarang 44×56 sudah pas), tekan-tahan = klik kanan (Slint belum tentu meneruskan gestur tekan-tahan; [perlu uji]). Auto-hide dimatikan di layar sentuh (Seelen 2.7.0).
- [ ] [DOCK-031] P3 | belum | Roda mouse di atas slot banyak jendela berputar antar jendela (kebiasaan beberapa dock). Opsional.

### Cache dan data

- [ ] [DOCK-032] P1 | sebagian | Ikon pin hilang/rusak: sekarang huruf awal (ada) dan pin bawaan yang tidak ada belum disembunyikan (3b). Tambah: ikon cadangan generik (bukan hanya huruf) dan log penyebab (path dicari, kode `ShellExecuteW`).
- [ ] [DOCK-033] P2 | sebagian | Invalidasi `pins.cache`: kecocokan saat ini hanya nama dan target (`pins_match_cache`). Setelah aplikasi diperbarui (ikon berubah) cache tetap lama sampai config diubah. Tambahkan cap waktu/ukuran berkas exe di header cache, atau umur maksimum seperti `apps.cache` (6 jam, D20).
- [ ] [DOCK-034] P2 | belum | Pin aplikasi UWP/Store: target `shell:AppsFolder\<AUMID>` lewat `ShellExecuteW`; ikon lewat `IShellItemImageFactory` dari item shell (sudah dipakai launcher). LTSC tanpa Store, jadi hanya aplikasi UWP inbox (Settings dll.). [perlu uji]
- [ ] [DOCK-035] P2 | belum | Pin berbasis path rapuh bila path berubah (instalasi memindah folder). Simpan juga AUMID/nama shortcut, dan tawarkan "perbaiki pin" atau sembunyikan pin rusak setelah periode (3b).
- [ ] [DOCK-036] P2 | belum | Impor sekali pakai pin taskbar Windows (`User Pinned\TaskBar` + urutan dari `Taskband`): saat start pertama bila `config.toml` tidak ada, tanya atau jalankan lewat argumen `--import-taskbar-pins`. Membaca `.lnk` butuh `IShellLink` (belum dipakai; D? "tanpa IShellLink" di Tahap 2). Taskband `Favorites` tidak terdokumentasi [belum terverifikasi].
- [ ] [DOCK-037] P2 | belum | Berkas pin sendiri (`pins.toml`) terpisah dari `config.toml` (Q17), versi skema, tulis atomik (tulis ke berkas sementara lalu ganti nama) supaya crash saat menulis tidak merusak pin.
- [ ] [DOCK-038] P3 | belum | Ingat urutan slot non-pin antar sesi (sekarang hanya selama proses hidup). Rendah: non-pin sifatnya sementara.
- [ ] [DOCK-039] P3 | belum | Perubahan ikon dinamis (aplikasi memanggil `WM_SETICON`, mis. pemutar musik atau browser dengan favicon). Dengan DOCK-001 berbasis jendela, perbarui ikon saat `EVENT_OBJECT_NAMECHANGE` atau cek berkala hanya saat dock terlihat. [analisis agent]

### Pengaturan

- [ ] [DOCK-040] P2 | belum | Pengaturan inti (semua opsional, kunci `config.toml` dulu sesuai D37, GUI di Q21): mode auto-hide (Q19), ukuran ikon, margin, tampilkan Recycle Bin, tampilkan aplikasi non-pin, tampilkan hanya jendela monitor ini, jeda tooltip, aksi klik tengah, kunci item (cegah seret).
- [ ] [DOCK-041] P2 | belum | Opsi "sembunyikan aplikasi dari dock" (daftar exe yang diabaikan), seperti Seelen 1.9.11. Berguna untuk utilitas latar dengan jendela sesaat.
- [ ] [DOCK-042] P3 | belum | Kunci item/dock agar tidak bisa diseret atau di-unpin tidak sengaja (Seelen 2.2.0).
- [ ] [DOCK-043] P3 | belum | Opsi gabung/pisah jendela per aplikasi (mode "jangan gabung" Windows). Bawaan gabung (D34). [analisis agent] tidak diprioritaskan.

### Kasus tepi

- [ ] [DOCK-044] P1 | belum | Aplikasi UWP via ApplicationFrameHost: kunci slot sekarang exe, jadi Settings + Kalkulator + lain jadi SATU slot "ApplicationFrameHost". Pisahkan lewat AUMID jendela (`SHGetPropertyStoreForWindow`) atau nama dari jendela `CoreWindow` (Q18). Tanpa ini penghitung dan klik bergantian akan salah. [analisis agent dari `dock_model.rs` dan `windows_watch::exe_of`]
- [ ] [DOCK-045] P1 | belum | Dock topmost menutupi video/game layar penuh. Deteksi layar penuh (`ABN_FULLSCREENAPP` pada appbar, `HSHELL` 53/54 tak terdokumentasi, atau cek persegi jendela foreground = persegi monitor + `SHQueryUserNotificationState`) lalu sembunyikan/turunkan dock. Roadmap 3d hanya menyebut topbar, dock juga perlu. Seelen: bug "dock tampil saat aplikasi layar penuh" (di 2.x). [perlu uji]
- [ ] [DOCK-046] P2 | belum | Bedakan maksimal vs layar penuh sungguhan (pelajaran Seelen 2.3.11, #1019) sebelum menyembunyikan dock.
- [ ] [DOCK-047] P2 | belum | Jendela dengan properti `ITaskList_Deleted` (aplikasi memanggil `ITaskbarList::DeleteTab`) tidak boleh tampil. Baca lewat `GetPropW(hwnd, "ITaskList_Deleted")`. [sumber: ManagedShell]
- [ ] [DOCK-048] P2 | belum | Tolak `WS_EX_NOACTIVATE` tanpa `WS_EX_APPWINDOW` (ManagedShell dan Seelen melakukannya). Kasus nyata: jendela overlay aplikasi yang tak boleh jadi tombol taskbar.
- [ ] [DOCK-049] P2 | belum | Kelas jendela shell imersif yang tidak cloaked: `ApplicationFrameWindow` tanpa `WS_EX_WINDOWEDGE`, `Windows.UI.Core.CoreWindow`, `StartMenuSizingFrame`, `Shell_LightDismissOverlay`; juga `Windows.Internal.Shell.TabProxyWindow` (tab Edge). [sumber: ManagedShell dan Seelen]
- [ ] [DOCK-050] P2 | sebagian | Jendela proses elevated: `exe_of` gagal sehingga slot berdiri sendiri bernama judul jendela (ada, diuji). Tambahan: aksi aktifkan/minimize/restore harus lewat `WM_SYSCOMMAND` karena UIPI memblokir `ShowWindow`. `SetForegroundWindow` terhadap jendela elevated [perlu uji]. Tampilkan lencana perisai kecil? P3.
- [ ] [DOCK-051] P2 | belum | Jendela yang tidak merespons ("hung"): `IsHungAppWindow` untuk memudarkan ikon atau menawarkan "Tutup paksa" di menu. Seelen menolak proses frozen. [analisis agent] P3 untuk visual, P2 untuk tidak menggantung (jangan `SendMessage` ke jendela hung: pakai `SendMessageTimeout`/`PostMessage`).
- [ ] [DOCK-052] P2 | belum | Desktop virtual: jendela di desktop lain cloaked dan disaring. Taskbar Windows 10 punya pilihan "tampilkan jendela dari semua desktop"; default dan perilaku tepat di LTSC 21H2 [belum terverifikasi]. Tanpa fitur desktop virtual, penyaringan cloaked cukup.
- [ ] [DOCK-053] P2 | belum | Jendela `HSHELL_WINDOWREPLACING/REPLACED` (aplikasi mengganti HWND, mis. beralih mode): jangan anggap aplikasi tutup lalu buka baru; pertahankan posisi slot. Slot non-pin sudah berurutan tetap lewat kunci exe, jadi aman. [analisis agent]
- [ ] [DOCK-054] P2 | belum | Prompt UAC (consent.exe, SYSTEM) tidak terlihat bila dock/taskbar asli tersembunyi: Seelen menjadikannya item dock (#1980). Di Windows desktop aman UAC biasanya di desktop terpisah dan tidak tertutup; [perlu uji] bila installer yang meminta elevasi dari latar hanya mengedipkan tombol taskbar yang sudah kita sembunyikan (D26).
- [ ] [DOCK-055] P2 | belum | Layar berubah (resolusi, DPI, monitor dicabut): dock harus menghitung ulang posisi. Sekarang `place` hanya dipanggil saat isi berubah dan sekali saat setup; tidak ada pendengar `WM_DISPLAYCHANGE`/`WM_DPICHANGED`. ROADMAP Tahap 1 masih menandai ini terbuka untuk bar.
- [ ] [DOCK-056] P2 | belum | Ruang kerja: dock mengambang tidak menyisihkan ruang, jadi jendela maksimal ditutupi dock (bar status aplikasi tertutup). Pilihan: biarkan (gaya macOS awal), cadangkan sebagian area kerja lewat appbar (Seelen melakukannya), atau auto-hide mode overlap (Q19). Keputusan Andra.
- [ ] [DOCK-057] P2 | belum | Peluncuran dari dock "muncul di belakang jendela lain" (Seelen 2.8.11). Mashell: dock `WS_EX_NOACTIVATE`, jadi proses kita bukan foreground saat `ShellExecuteW`. Dokumentasi `SetForegroundWindow` menyebut proses yang menerima input terakhir boleh; klik pada dock termasuk input terakhir. [perlu uji] bahwa aplikasi hasil `ShellExecuteW` naik ke depan. Jangan pakai `AttachThreadInput` (Raymond Chen: bisa menggantung). [sumber: https://devblogs.microsoft.com/oldnewthing/20080801-00/?p=21393/]
- [ ] [DOCK-058] P3 | belum | Jendela berlapis banyak (dialog owned) saat aplikasi diklik: aktifkan jendela popup terakhir milik jendela utama (bukan hanya `hwnds[0]`). Ambil `GetLastActivePopup`. [analisis agent]
- [ ] [DOCK-059] P3 | belum | Aplikasi tanpa jendela terlihat tapi punya ikon tray (ditunda D5/Q15): tidak muncul di dock, tidak perlu dikerjakan.

### Aksesibilitas

- [ ] [DOCK-060] P2 | belum | Nama aksesibel per ikon (`accessible-role: button`, `accessible-label: nama + "berjalan, 2 jendela"`). Slint mendukung aksesibilitas lewat AccessKit; periksa dukungan UIA di Windows pada versi 1.19. [perlu uji]
- [ ] [DOCK-061] P2 | belum | Status tidak hanya lewat warna: titik aktif ungu vs abu hanya beda warna. Tambahkan perbedaan bentuk (garis memanjang untuk aktif) dan tooltip/label. 
- [ ] [DOCK-062] P3 | belum | Mode kontras tinggi Windows: gambar ulang dengan warna sistem. Slint belum membaca tema kontras tinggi sendiri [belum terverifikasi]. Prioritas rendah.
- [ ] [DOCK-063] P3 | belum | Skala teks aksesibilitas Windows ("Ukuran teks") memengaruhi tooltip, bukan ikon. Seelen memperbaiki ini di toolbar/dock (1.x). Uji tooltip dengan skala teks 150%.
- [ ] [DOCK-064] P2 | ada | Hormati "kurangi gerak" Windows untuk animasi Slint (otomatis di Slint 1.19). Animasi buatan sendiri lewat timer Rust harus membaca `SPI_GETCLIENTAREAANIMATION` sendiri.

### Performa/RAM

- [ ] [DOCK-065] P1 | ada | Pembaruan berbasis peristiwa `SetWinEventHook` dengan debounce 120 ms (D34), tanpa polling cepat. Satu timer 10 detik untuk Recycle Bin.
- [ ] [DOCK-066] P2 | sebagian | `EVENT_OBJECT_NAMECHANGE` dipasang untuk semua jendela. Terminal, browser, dan pemutar mengganti judul sering; tiap peristiwa memicu `list_windows()` penuh (EnumWindows + `GetWindowText` + `OpenProcess` + `QueryFullProcessImageName` per jendela). Dock tidak menampilkan judul, jadi cukup proses peristiwa nama bila HWND-nya belum dikenal atau judul lama kosong. [analisis agent] ukur CPU dengan Chrome/terminal aktif.
- [ ] [DOCK-067] P2 | belum | Cache `exe_of(pid)` per pid (dengan pembersihan saat jendela hilang) agar tidak membuka proses berulang. [analisis agent]
- [ ] [DOCK-068] P2 | belum | `set_vec` di `apply` mengganti seluruh model tiap perubahan, memicu penggambaran ulang penuh pil. Sudah ada pembanding `*self.last == slots`. Biarkan; ukuran kecil. Catat bila nanti ada animasi per-item.
- [ ] [DOCK-069] P2 | belum | Ikon untuk non-pin (DOCK-001) harus dibatasi cache (LRU, mis. 32 ikon) dan dilepas saat jendela tutup, agar RAM tidak tumbuh.
- [ ] [DOCK-070] P3 | belum | Shell hook window (DOCK-004) berbiaya satu HWND message-only. Gabungkan satu jendela pesan untuk shell hook, `SHChangeNotifyRegister` (Recycle Bin), `TaskbarCreated`, dan `WM_DISPLAYCHANGE` supaya tidak ada banyak jendela tersembunyi.

### Ketahanan

- [ ] [DOCK-071] P2 | belum | Naikkan ulang topmost setelah aplikasi WinUI 3 atau keluar layar penuh membuat dock tersembunyi di belakang (Seelen 2.8.12, #2020). Opsional (D37), tanpa timer: lakukan pada peristiwa foreground berubah/`EVENT_SYSTEM_FOREGROUND` bila dock tidak lagi di atas (`GetWindow(GW_HWNDPREV)`), dengan debounce.
- [ ] [DOCK-072] P2 | belum | `TaskbarCreated` (Explorer restart): bila taskbar asli kembali tampil, sembunyikan lagi (D26), dan pasang ulang ruang kerja bila dipakai (Seelen 2.8.13, #2055). Opsional (D37).
- [ ] [DOCK-073] P2 | ada | Hook jendela aman dari panggilan bersarang (`try_borrow`), dilepas saat shutdown.
- [ ] [DOCK-074] P2 | belum | Sembunyikan taskbar asli dengan aman: Seelen 2.8.11 memperbaiki crash Explorer di Windows 10 akibat penyembunyian dalam loop tak berujung. Pastikan D26 tidak mengulang `SW_HIDE` dalam respons terhadap pesannya sendiri; gunakan penanda "sudah disembunyikan" dan batas percobaan. [sumber: changelog Seelen 2.8.11] [perlu uji]
- [ ] [DOCK-075] P3 | belum | Bila Explorer tidak berjalan sama sekali (kasus tepi ekstrem), shell hook dan appbar bisa berperilaku lain (`TaskbarCreated` tak pernah dikirim). Di luar lingkup (AGENTS: Explorer tetap berjalan).

## 4. API dan teknik Windows 10

| Hal | API / header / DLL | Versi minimal | Jebakan |
|---|---|---|---|
| Cacah jendela | `EnumWindows`, `IsWindowVisible`, `GetWindow(GW_OWNER)`, `GetWindowLongPtrW(GWL_EXSTYLE)` (user32) | Windows lama | `IsWindowVisible` benar untuk jendela cloaked. [sumber: Old New Thing 2020-03-02] |
| Cloaked | `DwmGetWindowAttribute(DWMWA_CLOAKED)` (dwmapi) | Windows 8 | Windows 10 21H2 aman. Jangan tolak cloak yang dibuat sendiri (Seelen punya kasus transien). |
| Peristiwa jendela | `SetWinEventHook` (user32), `WINEVENT_OUTOFCONTEXT` | Windows 2000 | Butuh pompa pesan di thread pemasang, callback harus murah. Sudah dipakai. |
| Shell hook | `RegisterShellHookWindow`, `RegisterWindowMessageW("SHELLHOOK")` (user32) | Windows 2000 | Tidak untuk umum; hanya jendela shell desktop itu. `HSHELL_FLASH`, `RUDEAPPACTIVATED`, `WINDOWREPLACED`. [sumber: learn.microsoft.com registershellhookwindow] |
| Proses → exe | `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`, `QueryFullProcessImageNameW` (kernel32) | Vista | Gagal untuk proses elevated/SYSTEM. Ada. |
| AUMID jendela | `SHGetPropertyStoreForWindow(hwnd, IID_IPropertyStore)` (shell32), `PKEY_AppUserModel_ID` | Windows 7 | Hanya baca. [perlu uji] pada jendela proses lain (spike `--debug-windows`, Q18). Dokumentasi menekankan jendela sendiri. |
| Aktivasi | `SetForegroundWindow`, `AllowSetForegroundWindow`, `LockSetForegroundWindow` | Windows 2000 | Syarat panjang; boleh bila proses menerima input terakhir. Jangan `AttachThreadInput`. [sumber: setforegroundwindow, Old New Thing 2008-08-01] |
| Minimize/restore elevated | `PostMessageW(hwnd, WM_SYSCOMMAND, SC_MINIMIZE/SC_RESTORE, 0)` | Windows lama | `ShowWindow` diblokir UIPI. WM_SYSCOMMAND hanya permintaan, aplikasi boleh menolak. [sumber: Old New Thing 2012-09-24] |
| Kedip | `FlashWindowEx` (pengirim), `HSHELL_FLASH` (penerima shell) | Windows XP | Penerima hanya lewat shell hook. |
| Show Desktop | `IShellDispatch4::ToggleDesktop` (shell32) | XP | Toggle, tak ada status. [perlu uji] di LTSC dengan taskbar tersembunyi. |
| Peluncuran | `ShellExecuteW` verb `open`/`runas`, `shell:AppsFolder\AUMID` | Windows 8 untuk AppsFolder | Nilai ≤ 32 = gagal. `runas` memunculkan UAC. |
| Drag-drop | `OleInitialize`, `RegisterDragDrop`, `IDropTarget` | Windows lama | Hanya satu drop target per HWND. [perlu uji] bentrok dengan winit. |
| DPI | manifest PMv2, `GetDpiForWindow`, `WM_DPICHANGED` | Windows 10 1703 | Lihat 2.10. |
| Recycle Bin | `SHQueryRecycleBinW`, `SHEmptyRecycleBinW`, `SHChangeNotifyRegister` | XP/Vista | Notifikasi tidak terjamin. Lihat RISET-FITUR 4. |
| Layar penuh | `SHQueryUserNotificationState`, `ABN_FULLSCREENAPP`, HSHELL 53/54 | Vista (query) | HSHELL 53/54 tak terdokumentasi. |
| Hotkey | `RegisterHotKey` (user32) | Windows 2000 | Tombol Windows dicadangkan OS, gagal bila sudah dipakai. |

## 5. Jebakan dari proyek lain

- Seelen UI: daftar riwayat perbaikan di https://github.com/eythaann/seelen-ui/blob/master/changelog.md (dibaca 27 Des 2026). Yang paling relevan: Explorer crash Windows 10 saat taskbar disembunyikan dalam loop (2.8.11), dock di belakang jendela setelah aplikasi WinUI 3 (2.8.12, #2020), ruang layar hilang setelah Explorer restart (2.8.13, #2055), prompt UAC tak terlihat (#1980), dock tidak boleh bersembunyi saat item diseret (2.8.0), dock/toolbar tidak di atas setelah keluar layar penuh (2.x), proses ditangguhkan tampil (1.10.0), taskbar dipulihkan selalu "bukan auto-hide" (1.10.4).
- ManagedShell/RetroBar/Cairo: pelajaran penyaringan jendela di `ApplicationWindow.cs` dan shell hook di `TasksService.cs`. Catatan khusus: "kehilangan overlay saat `WINDOWREPLACED`".
- Chromium: AUMID jendela browser dan aplikasi. https://chromium.googlesource.com/chromium/src/+/main/docs/windows_shortcut_and_taskbar_handling.md
- Raymond Chen: `AttachThreadInput` untuk merebut fokus bisa membuat aplikasi menggantung. https://devblogs.microsoft.com/oldnewthing/20080801-00/?p=21393/
- UIPI: `ShowWindow` pada jendela elevated gagal, Explorer memakai `WM_SYSCOMMAND`. https://devblogs.microsoft.com/oldnewthing/20120924-00/?p=6523

## 6. Pertimbangan untuk Mashell

- **D34 (kunci per exe)** bentrok dengan UWP (DOCK-044) dan PWA (Q18). Kunci perlu menjadi `exe + AUMID` untuk jendela yang punya AUMID eksplisit; tanpa itu, jatuh ke exe. Penyaringan harus mengubah `AppWindow` agar membawa `aumid: Option<String>`.
- **D20 (RAM)**: ikon non-pin (DOCK-001) via `WM_GETICON` tidak memuat ekstensi shell, tapi tetap harus diukur dengan `measure.ps1` (private MB), karena `GetIconInfo`/konversi RGBA 32 px per slot kecil (sekitar 4 KB per ikon) namun risikonya pada jendela UWP dan handle GDI. [analisis agent]
- **D26 (taskbar disembunyikan)** meningkatkan nilai dock: tak ada cadangan tampilan notifikasi kedip, UAC, atau tray. Indikator "perhatian" (DOCK-004) dan item UAC (DOCK-054) naik prioritas.
- **D36/D37**: klik ulang = minimize, auto-hide, dan topmost-ulang opsional. Fitur yang mengubah perilaku umum (auto-hide, minimize-on-click bila tidak sesuai kebiasaan Andra) bersifat opsional.
- **Anggaran RAM**: semua usulan di sini kecil, kecuali pratinjau (berkas THUMB) dan menu (berkas MENU). Satu jendela pesan tersembunyi bersama (DOCK-070) lebih murah daripada banyak.
- **Tabrakan dengan keputusan**: (1) ARCHITECTURE "dock tidak appbar" vs DOCK-056 (ruang kerja). (2) "Tidak ada animasi yang berjalan terus saat idle" vs magnifikasi/pantulan (DOCK-016/017). (3) D20 melarang ikon exe di proses utama, bertabrakan dengan DOCK-001 bila diwujudkan lewat shell; solusi `WM_GETICON` tidak melanggar tapi harus dicantumkan sebagai pengecualian eksplisit di DECISIONS (usul).

## 7. Usul pertanyaan terbuka untuk Andra

- **Ruang kerja dock**: dock hanya mengambang menutupi bagian bawah jendela (sekarang), menyisihkan ruang lewat appbar, atau hanya menyisihkan saat tidak auto-hide. Pilihan: mengambang / appbar / ikut mode auto-hide.
- **Ikon aplikasi non-pin**: boleh memakai ikon dari jendela (`WM_GETICON`) di proses utama walau D20 membatasi ikon dari exe? Pilihan: ya (ukur RAM) / tetap huruf awal / proses anak berkala.
- **Win+angka**: pakai kombinasi lain (Alt+angka) atau coba Win+angka lewat hook keyboard? Pilihan: Alt+angka / Win+angka / tidak perlu.
- **Perilaku klik tengah**: instance baru (seperti taskbar) atau tutup jendela (seperti Seelen)? Pilihan: instance baru / tutup / bisa diatur.
- **Dock di aplikasi layar penuh**: sembunyi otomatis bawaan aktif (usul agent untuk topbar, sama untuk dock)? Pilihan: aktif / opsional mati.
- **Impor pin taskbar Windows**: sekali saat pertama kali jalan, atau tidak perlu? Pilihan: otomatis sekali / tombol di Pengaturan / tidak.
- **Pemisahan jendela per aplikasi** (mode "jangan gabung"): perlu? Pilihan: tidak perlu / opsional nanti.
- **Magnifikasi dan pantulan ikon**: perlu sama sekali, atau cukup transisi hover? Pilihan: tidak / hanya pantulan peluncuran / semua (setelah ukur CPU).

## 8. Sumber (diakses 27 Des 2026 kecuali dicatat)

Resmi (Microsoft):
- https://devblogs.microsoft.com/oldnewthing/20071008-00/?p=24863 (blog resmi, Alt+Tab, tool window/app window)
- https://devblogs.microsoft.com/oldnewthing/20200302-00/?p=103507 (cloaked)
- https://devblogs.microsoft.com/oldnewthing/20120924-00/?p=6523 (UIPI, WM_SYSCOMMAND)
- https://devblogs.microsoft.com/oldnewthing/20041124-00/?p=37213 (drop pada tombol taskbar)
- https://devblogs.microsoft.com/oldnewthing/20080801-00/?p=21393/ (AttachThreadInput)
- https://learn.microsoft.com/en-us/windows/desktop/api/winuser/nf-winuser-registershellhookwindow
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-flashwindowex
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindow
- https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-geticon
- https://learn.microsoft.com/en-us/windows/win32/shell/appids
- https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions
- https://learn.microsoft.com/en-us/windows/win32/shell/ishelldispatch4-toggledesktop
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shgetstockiconinfo
- https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows
- https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec (pintasan taskbar)
- https://support.apple.com/en-me/guide/mac-help/mchlp1119 (pengaturan Dock macOS, resmi Apple)

Kode (dibaca dari klon dangkal 27 Des 2026; hanya perilaku dicatat, tidak ada yang disalin):
- https://github.com/eythaann/seelen-ui (GPL; `interactable.rs`, `snapshot.rs`, `hook_dll`, `changelog.md`)
- https://github.com/cairoshell/ManagedShell (MIT; `ApplicationWindow.cs`, `TasksService.cs`)
- https://github.com/slint-ui/slint/blob/master/CHANGELOG.md

Komunitas:
- https://www.winhelponline.com/blog/backup-pinned-taskbar-shortcuts-restore/
- https://www.tenforums.com/tutorials/25732-always-sometimes-never-combine-taskbar-buttons-windows-10-a.html
- https://winaero.com/all-ways-to-open-a-new-instance-of-the-running-app-in-windows-10
- https://computerhope.com/tips/tip91.htm (konflik soal Ctrl+klik)
- https://winaero.com/taskbar-thumbnail-hover-delay-windows-10 (ExtendedUIHoverTime default 400 ms)

Konflik/catatan sumber: (1) Ctrl+klik admin (computerhope) vs berputar (Microsoft): dipakai versi Microsoft. (2) Old New Thing 2007 membahas Alt+Tab, bukan taskbar. (3) Dokumentasi `FlashWindowEx` yang terambil tidak memuat nilai flag `FLASHW_*`, saya tidak menuliskan nilainya dari ingatan.
