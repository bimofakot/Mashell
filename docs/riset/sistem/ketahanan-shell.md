# Ketahanan Shell (Taskbar, Explorer, DPI, Sleep) — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D9, D26, D29, D43, Tahap 5

## 1. Ringkasan

Mashell berjalan berdampingan dengan `explorer.exe` tanpa menggantikan atau mematikannya (aturan keras #3). Saat fitur *sembunyikan taskbar Windows* (D26) diaktifkan di Tahap 5, ketahanan shell wajib menjamin dua hal: **taskbar tidak pernah hilang permanen** (selalu dipulihkan saat keluar normal, panic, maupun Ctrl+Alt+Q), dan Mashell tetap pulih otomatis saat `explorer.exe` restart, resolusi/DPI berubah, atau PC bangun dari *sleep*.

## 2. Peta perilaku & checklist ketahanan

- `P1` **Sembunyikan & pulihkan taskbar (D26):**
  - Cari `Shell_TrayWnd` (`FindWindowW`) dan sembunyikan dengan `ShowWindow(hwnd, SW_HIDE)`.
  - Wajib panggil `ShowWindow(hwnd, SW_SHOW)` + `SHAppBarMessage(ABM_REMOVE, ...)` di **semua jalur keluar**: `quit()`, `panic::set_hook`, `SetConsoleCtrlHandler` / `WM_QUERYENDSESSION` / `WM_ENDSESSION`, serta argumen darurat `--restore-taskbar` (atau `--quit`).
  - **Jangan** ubah `Shell` di registry (`HKLM\...\Winlogon`) karena melanggar aturan #3 dan butuh admin.
- `P1` **Explorer restart (`TaskbarCreated`):**
  - Daftarkan pesan `RegisterWindowMessageW("TaskbarCreated")` di jendela pesan tersembunyi yang sudah ada (`src/win/instance.rs` / `shell.rs`).
  - Saat diterima: daftarkan ulang appbar (`ABM_NEW` + `ABM_SETPOS`), paksa topbar `y = 0`, dan bila opsi D26 aktif, sembunyikan ulang `Shell_TrayWnd` yang baru lahir.
- `P1` **Perubahan DPI / resolusi (`WM_DISPLAYCHANGE`, `WM_DPICHANGED`):** hitung ulang lebar/tinggi topbar dan posisi dock.
- `P2` **Bangun dari Sleep (`PBT_APMRESUMEAUTOMATIC`):** refresh status Wi-Fi, jam, dan daftar jendela dock.

## 3. Jebakan teknis

- Jika Mashell di-kill paksa lewat Task Manager (`TerminateProcess`), panic hook tidak jalan! Karena itu:
  1. Simpan flag kecil atau sediakan shortcut / command `--restore-taskbar` yang memanggil `ShowWindow(FindWindowW("Shell_TrayWnd"), SW_SHOW)` tanpa menjalankan UI.
  2. Saat Mashell start kembali, appbar lama sudah dibersihkan di v0.1.8 (`y = 0`), dan saat keluar normal taskbar otomatis dipulihkan.
- Saat taskbar di-`SW_HIDE`, Windows tidak lagi memberi ruang kerja untuk taskbar di bawah layar — sehingga dock Mashell mendapat ruang penuh di tepi bawah.
