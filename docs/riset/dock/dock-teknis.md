# Dock — API, Jebakan & Sumber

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
