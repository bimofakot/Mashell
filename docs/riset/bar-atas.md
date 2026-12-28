# Bar atas — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D19, D26, D35, D37, Q7, Q21, Q22, Tahap 3e

Berkas kembaran: `kontrol-sistem.md` (awalan SYS, volume/jaringan/dll). Berkas ini berawalan BAR.

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak diperiksa ke sumber.

## 1. Ringkasan

Bar (`src/main.rs`, `ui/bar.slint`, `src/win/appbar.rs`) sudah punya appbar atas, jam, CPU, RAM, nama user, empat pintasan, dan pil pembaruan. Celah utama: (1) pesan appbar (`ABN_FULLSCREENAPP`, `ABN_POSCHANGED`) belum ditangani; (2) ukuran bar hanya dihitung sekali saat start, jadi ganti skala/resolusi tidak diikuti; (3) nama yang tampil adalah nama login, tanpa foto dan tanpa menu; (4) hari/bulan dikodekan dalam bahasa Inggris.

## 2. Temuan

### 2.1 Appbar dan layar penuh

- `ABN_FULLSCREENAPP` dikirim saat aplikasi layar penuh dibuka (`lParam` bukan nol) atau yang terakhir ditutup. Appbar diharapkan turun ke bawah z-order lalu naik lagi. [sumber: https://learn.microsoft.com/en-us/windows/win32/shell/application-desktop-toolbars]
- `ABN_POSCHANGED` dikirim saat taskbar atau appbar lain berubah; balas dengan `ABM_QUERYPOS` + `ABM_SETPOS` lalu pindahkan jendela. Dokumentasi juga meminta `ABM_ACTIVATE` dan `ABM_WINDOWPOSCHANGED` diteruskan. [sumber: sama]
- `appbar.rs` mendaftarkan `uCallbackMessage = WM_APP + 1`, tetapi di berkas yang dibaca tidak ada penanganannya. **[analisis agent]** perlu subclass jendela bar.
- `SHQueryUserNotificationState` membedakan layar penuh (`QUNS_BUSY`), D3D eksklusif, dan mode presentasi. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state] **[analisis agent]** cukup sebagai cadangan; jalur utama tetap notifikasi appbar.
- Setelah Explorer restart, appbar harus didaftarkan ulang saat pesan `TaskbarCreated`. **[belum terverifikasi]**

### 2.2 DPI dan monitor

- `register_top` memakai `SM_CXSCREEN` (monitor utama) dan tinggi dari `scale_factor` sekali saja. **[analisis agent]** perlu daftar ulang posisi pada `WM_DPICHANGED` / `WM_DISPLAYCHANGE`. **[perlu uji]** ganti skala 100→150% saat jalan.

### 2.3 Jam, CPU, RAM

- `GetLocalTime` mengikuti zona waktu lokal. Nama hari/bulan dari array Inggris di `main.rs`; format sesuai pengaturan Windows bisa lewat `GetDateFormatEx`/`GetTimeFormatEx`. **[belum terverifikasi]**
- CPU dari selisih `GetSystemTimes`, RAM dari `GlobalMemoryStatusEx`, timer 1 detik. **[analisis agent]** sudah murah. Angka CPU bisa beda dari Task Manager Windows 10. **[belum terverifikasi]**
- **[analisis agent]** `set_*_text` dipanggil tiap detik; jam hanya berubah per menit. Perlu diukur apakah nilai sama memicu gambar ulang sebelum dioptimalkan. **[perlu uji]**

### 2.4 Profil dan menu

- `GetUserNameW` memberi nama login, bukan nama tampilan. Nama tampilan: `GetUserNameExW(NameDisplay)`, bisa gagal di akun lokal. **[belum terverifikasi]**
- Foto akun: jawaban komunitas menyebut registri `HKLM\...\AccountPicture\Users\<SID>` (nilai seperti `Image192`), tetapi jalur lengkap dan folder berkasnya tidak konsisten antar jawaban. [sumber: https://learn.microsoft.com/en-us/answers/questions/1195464/how-to-locate-local-user-account-image-path, komunitas] **[perlu uji]** di LTSC; fallback inisial (Q7).
- Aksi menu: kunci `LockWorkStation`, keluar akun `ExitWindowsEx(EWX_LOGOFF)`, tidur `SetSuspendState`, mulai ulang/matikan `shutdown.exe`. Tanpa admin untuk pengguna biasa. **[belum terverifikasi]** **[perlu uji]**

### 2.5 URI pintasan di 21H2

- Terdaftar di dokumentasi Microsoft: `ms-settings:sound`, `apps-volume`, `network-status`, `network-wifi` (hanya bila ada adapter), `bluetooth`, `batterysaver` (hanya berbaterai), `display`, `nightlight`, `powersleep`, `dateandtime`, `yourinfo`, `signinoptions`, `windowsupdate`, `about`. Ketersediaan bisa beda per versi/SKU. [sumber: https://learn.microsoft.com/en-us/windows/uwp/launch-resume/launch-settings-app]
- `ms-availablenetworks:` dan `ms-actioncenter:` (dipakai `main.rs`) tidak ada di bagian yang diperiksa. **[belum terverifikasi]**; ROADMAP mencatat klik kedua tidak menutup flyout.

### 2.6 Pil pembaruan, ikon, pengaturan

- Pil "Update X: mulai ulang" sudah ada (D35). Q22 meminta lebih mencolok dan tampil juga di Pengaturan.
- Ikon: glyph `Segoe MDL2 Assets` (bawaan Windows 10) dan wifi digambar `Path` (D25). Jangan bergantung pada Segoe Fluent Icons (font Windows 11). **[belum terverifikasi]**
- **[analisis agent]** pengaturan: kunci `config.toml` dulu (D37), GUI belakangan (Q21).

## 3. DAFTAR PERIKSA

Format: `- [ ] [KODE-nnn] Prioritas | status-di-kode | deskripsi`. P1 = standar semua produk, P2 = umum, P3 = pemanis, X = sengaja tidak dikerjakan.

### Appbar

- [ ] [BAR-001] P1 | ada | Appbar atas, ruang layar disisihkan, dilepas saat keluar dan panic.
- [ ] [BAR-002] P1 | belum | Tangani `ABN_FULLSCREENAPP`: bar tidak menutupi video/game (opsional sesuai D37).
- [ ] [BAR-003] P1 | belum | Tangani `ABN_POSCHANGED`: atur ulang posisi.
- [ ] [BAR-004] P1 | belum | Ikuti perubahan DPI dan resolusi saat berjalan.
- [ ] [BAR-005] P2 | belum | Daftar ulang setelah Explorer restart (`TaskbarCreated`). [perlu uji]
- [ ] [BAR-006] P3 | belum | Bar di monitor kedua (ditunda bersama multi-monitor).

### Isi tengah

- [ ] [BAR-007] P1 | ada | Jam dan tanggal lokal.
- [ ] [BAR-008] P2 | belum | Format jam/tanggal ikut pengaturan Windows atau bisa diatur (12/24 jam, bahasa).
- [ ] [BAR-009] P2 | ada | CPU% dan RAM terpakai/total.
- [ ] [BAR-010] P3 | belum | Klik jam membuka kalender/`ms-settings:dateandtime`; klik CPU/RAM membuka Task Manager.

### Profil

- [ ] [BAR-011] P2 | sebagian | Nama pengguna: nama tampilan dengan fallback nama login.
- [ ] [BAR-012] P3 | belum | Foto akun bulat kecil, fallback inisial (Q7). [perlu uji]
- [ ] [BAR-013] P2 | belum | Menu profil: kunci, keluar akun, tidur, mulai ulang, matikan (konfirmasi untuk yang merusak sesi).
- [ ] [BAR-014] P2 | belum | Menu profil: Pengaturan Mashell, tentang/versi, mulai ulang dan keluar Mashell (Q22).
- [ ] [BAR-015] P2 | belum | Menu tertutup lewat Esc dan klik di luar.

### Pintasan, pembaruan, tampilan

- [ ] [BAR-016] P1 | ada | Tombol wifi, volume, notifikasi, pengaturan.
- [ ] [BAR-017] P2 | belum | Klik kedua menutup flyout (lihat SYS). [perlu uji]
- [ ] [BAR-018] P2 | ada | Pil pembaruan, klik = mulai ulang.
- [ ] [BAR-019] P3 | sebagian | Pil pembaruan lebih mencolok, juga di Pengaturan.
- [ ] [BAR-020] P2 | belum | Tooltip untuk ikon bar.
- [ ] [BAR-021] P2 | sebagian | Tombol × mudah terklik: pindahkan ke menu profil.
- [ ] [BAR-022] P2 | belum | Pengaturan: tampil/sembunyikan CPU, RAM, tanggal, nama.
- [ ] [BAR-023] X | n/a | Ikon tray dan isi notifikasi di bar (D5).
- [ ] [BAR-024] X | n/a | Blur akrilik (di luar v1).

## 4. Pertanyaan terbuka

- Bahasa tanggal: tetap Inggris, Indonesia, atau ikut Windows?
- Tombol ×: tetap di kiri atau pindah ke menu?
- Foto akun: dicoba dari registri, atau cukup inisial?

## 5. Sumber (diakses 28 Des 2026, sebagian dari salinan tersimpan alat fetch)

- https://learn.microsoft.com/en-us/windows/win32/shell/application-desktop-toolbars
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state
- https://learn.microsoft.com/en-us/windows/uwp/launch-resume/launch-settings-app
- https://learn.microsoft.com/en-us/answers/questions/1195464/how-to-locate-local-user-account-image-path (komunitas)
