# RISET-FITUR.md — Riset untuk temuan dan permintaan fitur setelah uji 0.1.3

Dibuat 27 Des 2026 dari hasil uji Andra di Windows 10 LTSC dan riset web (Seelen UI, dokumentasi Microsoft, Chromium, diskusi pengembang). Isinya bahan keputusan untuk `DECISIONS.md` (Q17 sampai Q24) dan `ROADMAP.md` (Tahap 3b sampai 5). Yang bertanda **[analisis agent]** adalah kesimpulan agent, bukan kutipan sumber. Yang bertanda **[perlu uji]** belum terbukti di Windows.

Aturan baca: kode `src/win/*` tidak bisa dibuild di sandbox Linux, jadi apa pun di sini yang menyangkut Win32 harus dibuktikan lewat build Andra.

## 1. Bug Alt+Tab di 0.1.3

Gejala (Andra): menekan Alt+Tab langsung memilih satu jendela. Alt tidak bisa ditahan sambil menekan Tab berulang.

Yang diketahui dari kode:
- Mashell tidak memasang hook keyboard dan tidak memanggil `keybd_event`/`SendInput`. Satu-satunya pemakaian tombol adalah `RegisterHotKey` untuk Ctrl+Alt+Q dan Alt+Space (`src/win/hotkey.rs`), bukan Alt+Tab.
- Sebelumnya (26 Des 2026) Mashell pernah muncul di daftar Alt+Tab. Itu sudah diperbaiki lewat `set_tool_window` (buang `WS_EX_APPWINDOW`, beri `WS_EX_TOOLWINDOW`). Lihat `LOG.md`.
- Yang baru di 0.1.3 untuk dock: `TouchArea` (hover dan klik), `SetForegroundWindow` lewat `windows_watch::activate`, timer 10 detik yang memanggil `SHQueryRecycleBinW`, dan pembaruan versi lewat mekanisme D35.
- Pembaruan jendela dock (`set_size`, `set_position`) terjadi setiap peristiwa jendela, termasuk saat fokus pindah. Itu sudah ada sejak 0.1.2 dan hanya jalan bila susunan slot berubah.

Latar dari sumber (analogi, bukan bukti untuk kasus ini):
- Sistem mengizinkan `SetForegroundWindow` bila pengguna menekan Alt atau melakukan aksi yang membuat sistem sendiri mengganti jendela latar depan (CodeProject, "How to bring window to top with SetForegroundWindow"). Cara lama memaksanya adalah menyuntik tombol Alt dengan `keybd_event`. Cara itu terkenal bisa membuat status Alt "tersangkut".
- Banyak laporan aplikasi lain (Wine, SDL, Blender, openMSX) tentang status tombol Alt yang tidak sinkron setelah berpindah jendela dengan Alt+Tab. Artinya gejala "Alt terasa tersangkut" punya banyak sebab di luar kode pengganti shell.

**[analisis agent]** Penyebab belum diketahui. Jangan menambal tanpa bukti. Urutan yang masuk akal: tentukan dulu apakah Mashell penyebabnya, lalu cari potongan mana.

### Matriks uji untuk Andra (setiap baris: Alt+Tab menahan Alt, tekan Tab 3 kali)

| # | Kondisi | Bila bug HILANG berarti |
|---|---|---|
| T1 | Keluar dari Mashell (Ctrl+Alt+Q), lalu Alt+Tab | Mashell memang penyebab. Bila bug TETAP, bukan Mashell (Windows, driver keyboard, perangkat lunak lain). |
| T2 | Jalankan exe rilis 0.1.2 (dari halaman rilis GitHub) saja | Bug muncul sejak 0.1.3, penyebabnya di potongan 4. Bila bug ada juga di 0.1.2, bukan dari potongan 4 (cek potongan 3 atau pembaruan). |
| T3 | 0.1.3 berjalan, mouse jauh dari dock saat Alt+Tab, dan dock belum pernah diklik/disorot sejak start | Penyebab terkait hover atau klik pada dock (`TouchArea`, `SetForegroundWindow`). |
| T4 | 0.1.3 berjalan, ulangi T3 tepat setelah timer 10 detik berbunyi vs sesaat setelah start | Penyebab terkait polling Recycle Bin (`SHQueryRecycleBinW`). |
| T5 | Tekan Alt sebentar, Win sebentar, Shift/Ctrl, lalu coba keyboard layar (`osk`) untuk melihat modifier yang menyala | Ada modifier yang tersangkut. |
| T6 | `check_updates = false` di atas `config.toml`, mulai ulang Mashell | Penyebab terkait unduhan atau `curl.exe` (kecil kemungkinannya). |

Catat hasil T1, T2, T3 dulu. Tiga itu sudah menyempitkan banyak.

### Rencana diagnosis di kode (sesi berikutnya, `fix/alt-tab`)

Tambahkan mode `mashell --debug-alt-tab <detik>` yang mencatat ke `mashell.log`: setiap peristiwa jendela latar depan (HWND, kelas, judul, exe), apakah jendela milik Mashell pernah jadi latar depan, status `GetAsyncKeyState(VK_MENU/VK_TAB)` tiap peristiwa, dan setiap kali dock memanggil `set_size`/`set_position`/`activate`. Bandingkan log saat Alt+Tab normal (T1) dan saat bug. Perbaiki hanya setelah log menunjuk sebabnya.

## 2. Pin Notepad: "ikon pin kosong" dan "gagal membuka"

Dari `mashell.log`: `WARN ikon pin kosong` dan `WARN gagal membuka Notepad`.

- Pin Notepad adalah pin bawaan (`src/config.rs`, target `notepad.exe`), dipakai bila config tidak ada.
- Ikon kosong berarti `resolve_target` tidak menemukan `notepad.exe` di PATH, System32, atau folder Windows. Gagal membuka berarti `ShellExecuteW` juga tidak menemukannya (nilai kembali 32 atau kurang).
- **[analisis agent]** Dua gejala itu konsisten dengan `notepad.exe` yang memang tidak ada di PC itu, bukan galat kode atau UWP. Cek: `where notepad` dan `Get-Command notepad` di PowerShell. Bila tidak ada, perbaikannya di sisi bawaan (jangan pin program yang tidak ada), bukan di sisi pembukaan.
- Perbaikan yang diusulkan: log kode hasil `ShellExecuteW`, dan sembunyikan pin BAWAAN yang tidak ditemukan. Pin yang ditulis Andra di config tetap tampil dengan huruf awal supaya salah ketik kelihatan.

## 3. Memisahkan PWA (YouTube Music) dari Chrome biasa

Sekarang kunci pengelompokan slot adalah path exe (`dock_model.rs`, D34), jadi PWA Chrome dan Chrome biasa (exe sama) jadi satu slot.

Dari sumber:
- Windows mengelompokkan jendela yang punya AppUserModelID (AUMID) sama ke satu ikon taskbar. Tiap jendela bisa punya AUMID sendiri lewat properti `System.AppUserModel.ID`, diakses lewat `SHGetPropertyStoreForWindow` (dokumentasi Microsoft, "Application User Model IDs" dan sampel AppID Window Property).
- Chrome memberi AUMID pada dua jenis jendela: jendela browser dan jendela aplikasi (web app/PWA, jendela yang dibuka lewat `--app-id` atau `--app`). AUMID keduanya memuat nama profil (dokumen Chromium "Windows Shortcut and Pinned Taskbar Icon handling").
- **[analisis agent]** Jadi AUMID per jendela adalah penanda yang sama dengan yang dipakai taskbar Windows untuk memisahkan PWA dari browser. Itu lebih murah dan lebih tepat daripada membaca command line proses (yang butuh akses memori proses atau WMI, bertentangan dengan semangat D20).
- **[perlu uji]** Membaca (bukan menulis) properti AUMID jendela milik proses lain lewat `SHGetPropertyStoreForWindow`. Dokumentasi menekankan penggunaan untuk jendela sendiri. Lakukan spike kecil lewat `--debug-windows` yang mencetak AUMID tiap jendela, jalankan di PC Andra dengan Chrome biasa + YouTube Music terbuka, sebelum mengubah `dock_model`.
- Bila AUMID tidak terbaca dari proses lain, cadangan: bedakan lewat kelas atau judul jendela, atau lewat command line (opsional, dengan ongkos RAM/waktu).
- Ikon: slot non-pin tampil dengan huruf awal karena D20 melarang ikon exe di proses utama. PWA akan tampil dengan huruf awal ("Y") sampai ada cache ikon untuk jendela (Q18). Dengan Pin to dock (3c), PWA yang di-pin bisa memakai ikon dari shortcut `.lnk`-nya lewat proses anak.

## 4. Klik ulang = minimize

Perilaku umum dock (macOS, taskbar Windows): jendela tunggal yang sedang di depan diminimalkan saat ikonnya diklik lagi. Usul implementasi: perluas `click_action` dengan `Minimize(hwnd)` bila `hwnds.len() == 1` dan jendela itu sedang foreground. `ShowWindow(SW_MINIMIZE)`. Murni dan bisa dites di Linux. Untuk jendela banyak, siklus HWND (D36) tidak berubah.

## 5. Recycle Bin realtime

- `SHQueryRecycleBinW` hanya mengembalikan ukuran dan jumlah item, tanpa pemberitahuan perubahan (dokumentasi Microsoft). Dengan root path null atau kosong hasilnya untuk semua drive.
- Pemberitahuan perubahan shell: `SHChangeNotifyRegister` mengirim pesan ke sebuah HWND, dan beberapa pemberitahuan bisa digabung (dokumentasi Microsoft). Folder Recycle Bin sendiri mendaftar ke pemberitahuan ini lewat lokasi khusus `CSIDL_BITBUCKET` (terlihat di kode ReactOS, implementasi tiruan Windows).
- Catatan kehati-hatian: ada laporan (Microsoft Q&A, Juli 2026) bahwa ikon Recycle Bin tidak ter-refresh setelah operasi `IFileOperation`/`SHFileOperation` sampai folder dibuka, walau `SHChangeNotify` dipanggil. Jadi pemberitahuan tidak bisa dijamin.
- **[analisis agent]** Rancangan: jendela pesan tersembunyi (message-only) di thread UI, daftar ke `CSIDL_BITBUCKET`, tiap pesan hanya menandai "kotor" lalu menjadwalkan `SHQueryRecycleBinW` dengan debounce. Polling 10 detik diganti polling lambat (misalnya 60 detik) sebagai cadangan, bukan dihapus. Tanpa timer animasi, RAM nyaris sama. Ini Q20.
- Status aplikasi berjalan SUDAH berbasis peristiwa (`SetWinEventHook`, debounce 120 ms, D34). Bila Andra melihat tundaan, catat contohnya (aplikasi apa, berapa lama).

## 6. Auto-hide

### Dock (sembunyi bila ada jendela yang menutupi)
Referensi Seelen UI: mode sembunyi dock ada tiga: selalu tampil, auto-hide, atau sembunyi hanya saat ada jendela yang menumpuk (halaman fitur Seelen, "SeelenWeg"). Seelen juga punya riwayat perbaikan yang berguna sebagai daftar jebakan:
- v2.3.11: jendela maksimal terdeteksi sebagai layar penuh (#1019). Pelajaran: bedakan maksimal dan layar penuh sungguhan.
- v2.7.0: dock/toolbar tidak selalu di atas setelah keluar dari aplikasi layar penuh, hitbox auto-hide yang aneh, hitbox tak terlihat akibat flyout, dan dock tidak boleh muncul saat Apps Menu terbuka. Pelajaran: uji keluar-masuk layar penuh, dan flyout/launcher tidak boleh memicu dock.
- v2.7.0: auto-hide dimatikan di layar sentuh. v2.8.0: logika auto-hide untuk multi-monitor, dan dock/toolbar tidak boleh menyembunyikan diri saat item sedang di-drag.

**[analisis agent]** Untuk Mashell (satu monitor, multi-monitor ditunda): hitung persegi panjang jendela aplikasi (dari `windows_watch`, peristiwa sudah ada) yang berpotongan dengan persegi panjang dock, tanpa timer polling. Logika perpotongan dan histeresis murni, dites di Linux. Bawaan: selalu tampil (Q19).

### Topbar (sembunyi saat layar penuh)
- `SHQueryUserNotificationState` hanya melaporkan keadaan (mis. aplikasi D3D layar penuh eksklusif nilai 3, atau "sibuk" nilai 2 untuk aplikasi layar penuh atau mode presentasi) dan, menurut dokumentasi, tidak ada pemberitahuan saat aplikasi layar penuh mulai atau berhenti. Cocok untuk cek sesaat, bukan untuk pemicu.
- Pemicu yang lebih baik: appbar menerima `ABN_FULLSCREENAPP` dari shell (diuji pada Windows 10 22H2 dengan beberapa game, jawaban Microsoft Q&A). Mashell sudah mendaftarkan appbar (`src/win/appbar.rs`) tapi callback-nya ditunda sejak D17. Alternatif tak terdokumentasi: `WM_SHELLHOOKMESSAGE` dengan nilai HSHELL 53/54 untuk masuk/keluar layar penuh, tidak dianjurkan.
- Pelajaran Seelen di atas berlaku (maksimal bukan layar penuh, naik kembali ke atas setelah keluar layar penuh).

## 7. Launcher, menu profil, Pengaturan

Referensi Seelen UI (rilis dan halaman fitur):
- Item dock: menu klik kanan dengan tombol buka jendela baru (v2.1.0) dan ikon aplikasi (v2.7.0). Opsi sembunyikan aplikasi dari dock (v1.9.11). Penghitung instance (v2.2.0). Kunci item (v2.2.0). Pintasan Win+angka untuk item dock (v2.1.0), ide murah untuk Mashell nanti.
- Toolbar: modul pengguna (v2.1.0), modul klik (kalender, pengaturan cepat, bluetooth, notifikasi, menu daya), tombol auto-hide (v1.9.11).
- Pengaturan: satu jendela terpadu yang bisa dicari (halaman proyek di GitHub), dibuka tiap start pada versi lama (v2.2.0).
- Apps Menu / Start Menu: aplikasi, file, dan pencarian web. Sumber yang saya baca hanya menyebut ringkasannya, tidak merinci tampilan awal "pinned" vs "All apps". Rancangan di ROADMAP (tampilan awal pin, tombol "All apps" membuka daftar penuh) mengikuti pola menu Start Windows dan launcher modern, bukan salinan Seelen.
- **[analisis agent]** Dua daftar pin terpisah (dock dan launcher) butuh dua tabel (Q17). Pengaturan sebagai jendela Slint tambahan harus disembunyikan bukan dihancurkan (pola launcher) agar RAM tidak naik saat idle, dan dibuat lazy (tidak dibuat sebelum dibuka). Ini Q21.
- Aset: tetap buatan sendiri (UI-SPEC), Seelen hanya referensi perilaku.

## 8. Installer dan uninstaller

Opsi dari sumber:
- Inno Setup: satu `.exe` (tidak membuat MSI), skrip berbahasa Pascal, ada wizard dan editor, cukup untuk aplikasi sederhana. Bisa diotomatiskan lewat `ISCC.exe`.
- WiX: membuat MSI, hanya jalan di Windows, ada `cargo-wix` untuk proyek Rust. Lebih berat dikonfigurasi, cocok untuk lingkungan perusahaan.
- NSIS: skrip, dipakai Tauri untuk `-setup.exe` (Tauri memakai NSIS atau WiX).

**[analisis agent]** Rekomendasi Inno Setup (satu `.exe`, pilih folder, uninstaller otomatis, entri Tambah/Hapus Program, mudah dijalankan di runner Windows GitHub Actions). Catatan penting dengan D35: pembaruan otomatis menukar exe di tempat. Bila dipasang di `Program Files`, penukaran butuh admin dan gagal. Jadi bawaan installer sebaiknya per-pengguna (`%LOCALAPPDATA%\Programs\Mashell`, `PrivilegesRequired=lowest`), pengguna tetap boleh memilih folder lain. Bila memilih folder yang butuh admin, pembaruan otomatis harus mengunduh pemasang baru atau dimatikan: putuskan di Q24. Uninstaller perlu membersihkan `%LOCALAPPDATA%\Mashell` hanya atas persetujuan pengguna, mematikan Mashell yang berjalan, dan memulihkan taskbar (D26). `.exe` mandiri (D33) tetap dirilis bagi yang tidak mau installer.

## Sumber

- Seelen UI rilis dan fitur: https://seelen.io/apps/seelen-ui/customizable-shell , https://github.com/eythaann/seelen-ui , rilis v2.8.0, v2.7.0, v2.3.11, v2.2.0, v2.1.0, v1.9.11 di https://seelen.io/apps/seelen-ui/releases/
- AUMID: https://learn.microsoft.com/windows/win32/shell/appids , https://learn.microsoft.com/windows/win32/properties/props-system-appusermodel-id , https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shgetpropertystoreforwindow , https://learn.microsoft.com/en-us/windows/win32/shell/samples-appusermodelidwindowproperty
- Chromium, AUMID jendela browser dan aplikasi: https://chromium.googlesource.com/chromium/src/+/main/docs/windows_shortcut_and_taskbar_handling.md
- SetForegroundWindow dan status Alt: https://www.codeproject.com/Tips/76427/How-to-bring-window-to-top-with-SetForegroundWindo , https://bugs.winehq.org/show_bug.cgi?id=45385 , https://projects.blender.org/blender/blender/issues/103722
- Recycle Bin: https://learn.microsoft.com/el-gr/windows/win32/api/shellapi/nf-shellapi-shqueryrecyclebinw , https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shchangenotifyregister , https://doxygen.reactos.org/d2/d9e/CRecycleBinFolderViewCB_8cpp_source.html , https://learn.microsoft.com/en-us/answers/questions/5938073/how-to-refresh-recycle-bin-after-calling-(ifileope
- Layar penuh: https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate , https://learn.microsoft.com/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state , https://learn.microsoft.com/en-us/answers/questions/1163229/whether-full-screen-message-events-can-be-detected , https://learn.microsoft.com/en-us/answers/questions/1516325/is-there-a-way-to-detect-when-another-app-enters-f
- Installer: https://www.advancedinstaller.com/versus/wix-toolset/wix-toolset-vs-inno-setup-packaging-tool.html , https://www.advancedinstaller.com/choosing-the-right-windows-packaging-tool-as-developer.html , https://v2.tauri.app/distribute/windows-installer/ , https://github.com/elpiel/cargo-wix , https://users.rust-lang.org/t/how-to-make-an-installer-for-a-rust-program/89785
