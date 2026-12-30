# Autostart, Installer & Pembaruan — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D27, D35, D39, D40, D43, Q24

## 1. Ringkasan

Distribusi Mashell memakai dua bentuk rilis di GitHub Releases: `.exe` portabel mandiri dan installer Inno Setup per-pengguna (D39 / Q24, tanpa butuh hak admin). Pembaruan otomatis (D35) sudah aktif sejak v0.1.2 dengan verifikasi SHA-256 dan penukaran file exe saat keluar. Yang tersisa untuk Tahap 5 adalah **autostart opt-in** (D27) dan pemolesan akhir alur installer/uninstaller.

## 2. Peta perilaku & teknis

- `P1` **Autostart opt-in (D27):**
  - Gunakan Registry user-level `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` dengan nama nilai `"Mashell"` berisi path ter-kutip `"C:\...\mashell.exe"` (tanpa hak admin!).
  - Alternatif Folder Startup (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Mashell.lnk`) juga valid, namun Registry `HKCU\...\Run` lebih mudah dibaca/dihapus secara atomik dari kode Rust (`RegSetValueExW` / `RegDeleteValueW` via `Win32_System_Registry`).
  - Wajib **mati secara default** (`false`) dan hanya aktif jika pengguna menyalakannya di Pengaturan Mashell.
  - Uninstaller Inno Setup wajib menghapus kunci `HKCU\...\Run\Mashell` di `[Registry]` / `[UninstallDelete]`.
- `P1` **Pembaruan otomatis (D35):**
  - Tetap cek versi via GitHub Releases redirect + unduh aset + cocokkan berkas `.sha256` sebelum menukar exe.
  - Pada pemasangan Inno Setup per-pengguna (`%LOCALAPPDATA%\Programs\Mashell`), penukaran exe di folder itu tidak butuh UAC/admin.
- `P2` **Ikon aplikasi (`.ico` multi-ukuran, D29):** sematkan ke resource exe lewat `winresource` / `embed-resource` di `build.rs` setelah gaya logo (Q14) diputuskan.

## 3. Jebakan teknis

- Windows SmartScreen sering memperingatkan exe unsigned dari GitHub; dokumentasikan dengan jelas di `README.md` + sertakan checksum SHA-256 di setiap rilis agar pengguna bisa memverifikasi keaslian file.
- Saat Mashell berjalan dari lokasi sementara (`cargo run` di `target/debug`), jangan daftarkan path sementara ke autostart tanpa konfirmasi atau cegah bila path tidak berada di lokasi instalasi / rilis.
