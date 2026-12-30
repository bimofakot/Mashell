# System Tray Minimal — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D5, D19, D26, D51, Q15

## 1. Ringkasan

Agar taskbar Windows dapat disembunyikan penuh (D26) tanpa kehilangan akses ikon aplikasi latar belakang (OBS, Discord, Steam, input method), Mashell butuh **system tray minimal buatan sendiri** (D51). Di Windows 10 tanpa menyuntik DLL ke `explorer.exe`, tray dapat dibangun dengan mendaftarkan jendela tersembunyi berkelas `Shell_TrayWnd` / meniru protokol pesan `NIM_ADD`/`NIM_MODIFY`/`NIM_DELETE` (`WM_COPYDATA` dengan `SHELLTRAYDATA`), **atau** pendekatan hibrid aman: membaca ikon tray dari `ToolbarWindow32` milik `Shell_TrayWnd` / `NotifyIconOverflowWindow` lewat `UI Automation` / `TB_GETBUTTON` bila Explorer masih berjalan tersembunyi (`SW_HIDE`).

## 2. Peta perilaku standar

- `P1` Menampilkan ikon aplikasi tray yang aktif (tooltip saat hover, klik kiri buka/tutup jendela, klik kanan menu konteks aplikasi).
- `P1` Menyaring ikon duplikat dan ikon sistem bawaan yang sudah digantikan topbar Mashell (jam, suara, jaringan).
- `P2` Menyediakan tombol chevron (`^`) overflow popup jika ikon tray lebih dari 4–5 butir agar topbar tidak penuh.
- `P2` Pembaruan ikon saat aplikasi baru masuk/keluar tray atau mengganti ikon status (mis. mute/rekam).

## 3. API, jebakan & catatan teknis (Windows 10 LTSC)

- **Jalur paling aman tanpa suntik DLL:** `explorer.exe` tetap hidup (aturan keras #3) dan taskbar hanya di-`SW_HIDE` (D26). Karena `Shell_TrayWnd` masih ada di memori, aplikasi pihak ketiga tetap mengirim `Shell_NotifyIconW` ke Explorer! Mashell dapat:
  - Membaca daftar tombol tray dari `ToolbarWindow32` di dalam `Shell_TrayWnd` dan `NotifyIconOverflowWindow` via `UI Automation` (`IUIAutomation`, hanya saat tray dibuka/polling ringan) atau pesan `TB_BUTTONCOUNT` / `TB_GETBUTTON` (`VirtualAllocEx` + `ReadProcessMemory` pada Explorer — perlu hati-hati 32/64-bit, wajib 64-bit sama dengan Explorer LTSC x64).
  - Mengirim klik ke ikon tray dengan `PostMessageW(hwnd_owner, callback_msg, icon_id, WM_LBUTTONUP / WM_RBUTTONUP)` langsung ke jendela pemilik ikon, sehingga menu konteks aplikasi asli muncul di posisi kursor!
- **Jebakan penting:**
  - `explorer.exe` restart → handle `ToolbarWindow32` berubah; wajib deteksi pesan `TaskbarCreated` (`RegisterWindowMessageW("TaskbarCreated")`) untuk re-attach.
  - Ikon UWP/modern tertentu di Windows 10 kadang tidak memakai `TBBUTTON.dwData` standar → siapkan fallback nama dari UIA `Name` + ikon default bila `HICON` gagal diambil.
  - Hindari polling ketat < 1 detik; cukup event window / timer 2–3 detik atau saat flyout overflow dibuka agar RAM & CPU tetap ~0% idle.
