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

