# Dock — Daftar Periksa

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

