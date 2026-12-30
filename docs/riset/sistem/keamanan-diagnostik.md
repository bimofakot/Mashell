# Keamanan & Diagnostik — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: aturan keras #9/#10, D35, Tahap 5

## 1. Ringkasan

Sebagai shell ringan open-source yang berjalan tanpa hak admin (aturan #9), Mashell harus aman secara rantai pasokan (*supply chain*), menjaga privasi pengguna (tidak ada telemetri), dan mudah didiagnosis saat terjadi error di PC pengguna melalui log lokal yang terkendali ukurannya.

## 2. Peta perilaku & standar teknis

- `P1` **Log lokal terkendali (`%LOCALAPPDATA%\Mashell\mashell.log`):**
  - Sudah aktif sejak Tahap 1 (`src/log.rs`).
  - Tambahkan **rotasi ukuran sederhana** (mis. jika `mashell.log` > 1 MB saat startup, pindahkan ke `mashell.log.old` dan mulai file baru) agar tidak membengkak seiring pemakaian harian.
  - Jangan pernah mencatat data sensitif ke log (isi notifikasi pribadi, daftar SSID di sekitar, atau token/env sensitif).
- `P1` **Panic & crash diagnosis:**
  - `panic::set_hook` saat ini sudah memanggil `win::appbar::unregister()` dan menulis pesan panic ke `mashell.log`. Tambahkan pencatatan lokasi panic (`info.location()`) agar mudah dilacak bila user melapor issue di GitHub.
- `P1` **Rantai pasokan & dependensi (aturan #7):**
  - Gunakan hanya crate yang teraudit/populer (`slint`, `windows`, `raw-window-handle`); hindari menarik dependensi kripto/HTTP raksasa bila Win32/API standar atau implementasi kecil sudah cukup (mis. SHA-256 & HTTP via WinHTTP/PowerShell seperti sekarang).
  - `Cargo.lock` wajib di-commit ke repo agar build CI dan lokal selalu deterministik.
- `P1` **Privasi penuh:** tidak ada telemetri, analitik, atau koneksi keluar selain cek rilis GitHub yang bisa dimatikan lewat `check_updates = false`.
