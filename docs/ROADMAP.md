# ROADMAP.md

Tanda: `[x]` selesai dan teruji, `[~]` kode ada / menunggu uji, `[ ]` belum dikerjakan.

Aturan kerja:
- **1 PR per versi** dengan commit atomik terpisah per fitur (D49). Setiap rilis selesai, rapikan dokumen ini (pindahkan yang selesai ke ringkasan bawah dan perbarui target rilis aktif).
- **Anggaran RAM:** target total Mashell (bar + launcher + dock) **< 80 MB** (pembanding Seelen UI = 753,2 MB). Angka fakta wajib diukur dengan `scripts/measure.ps1` (kolom `Private_MB`) dan dicatat di `docs/PROGRESS.md`.

---

## Sedang berjalan (`Now`) — Target `v0.1.10`

Branch/PR aktif: **`feat/profile-picture`** (PR #25) — Tahap 4 (identitas, launcher pin, tray & flyout).

- [~] **Foto profil akun Windows (D50):** foto asli akun Windows di topbar & footer launcher dengan fallback inisial (*menunggu uji manual*).
- [ ] **Launcher pin default & tampilan awal (D45, D54):** klik kanan "Pin to launcher" ke `pins.toml`, tampilan awal selalu kembali ke pin saat dibuka ulang, daftar pin default aplikasi umum (otomatis sembunyi bila tidak terpasang), tombol "All apps".
- [ ] **System tray minimal & flyout topbar (D51):** tray ikon latar minimal + flyout buatan sendiri untuk suara, Wi-Fi (sinyal akurat), notifikasi, dan pengaturan cepat agar tidak bergantung penuh pada flyout Windows.

*Selesai bila:* seluruh fitur `v0.1.10` lulus uji manual di Windows 10, versi dinaikkan di `Cargo.toml`, `[Belum dirilis]` dipindah ke `[0.1.10]` di `CHANGELOG.md`, dan PR di-merge (*Create a merge commit*).

---

## Rencana berikutnya (`Next`)

### Tahap 4 (lanjutan) — Musik, Tema & Polesan (`v0.1.x` / menuju `v0.2.0`)

- [ ] **Widget musik di dock:** judul, sampul, sebelumnya/jeda/berikutnya lewat `Windows.Media.Control` (D13).
- [ ] **Animasi ringan:** transisi halus tanpa timer animasi saat idle.
- [ ] **Tema warna & Pengaturan lengkap (D52):** tema warna lewat `config.toml`; perluas jendela GUI Pengaturan Mashell untuk mengelola kunci ketahanan (D37), autostart (D27), cek pembaruan (D41), dan pin.

*Selesai bila:* widget musik & tema stabil, GUI Pengaturan terhubung ke logika nyata (tanpa stub), dan RAM total tetap < 80 MB.

### Tahap 3e — Realtime & Ketahanan (opsional, D37)

- [ ] **Recycle Bin realtime (D48):** `SHChangeNotifyRegister` ke jendela pesan tersembunyi + polling cadangan 60 detik, serta pemisahan jendela Recycle Bin dari File Explorer di dock.
- [ ] **Ketahanan appbar & DPI:** `TaskbarCreated`, `ABN_POSCHANGED`, naikkan topmost, dan tangani perubahan resolusi/DPI (aktif hanya bila dinyalakan di Pengaturan/`config.toml`).

### Tahap 5 — Pemakaian Harian (`v0.2.0` / menuju `v1.0.0`)

Syarat masuk: system tray & flyout (`D51`) sudah stabil agar pengguna tidak kehilangan kontrol saat taskbar Windows disembunyikan.

- [ ] **Sembunyikan taskbar Windows penuh (D26):** sembunyikan `Shell_TrayWnd` & `Shell_SecondaryTrayWnd` dengan pemulihan wajib saat keluar normal, panic, `Ctrl+Alt+Q`, `--restore-taskbar`, dan `TaskbarCreated`.
- [ ] **Autostart opt-in (D27):** atur `HKCU\...\Run` lewat `config.toml` (`autostart = true`) dan `--autostart on/off`.
- [ ] **Logo & ikon aplikasi (D29, Q14, D53):** pilih gaya logo (Q14), sematkan `.ico` multi-ukuran lewat `build.rs`, dan sesuaikan warna aksen pil "Update X".
- [ ] **Lepas tombol `×` di topbar:** setelah jalur keluar lewat menu profil (D53) & `Ctrl+Alt+Q` (D17) teruji stabil.
- [~] **Verifikasi pembaruan (D41):** pastikan alur cek & konfirmasi pembaruan (terpasang vs portable) teruji penuh saat rilis baru terbit.
- [ ] **Audit RAM akhir:** ukur ulang dengan `scripts/measure.ps1`, bandingkan dengan Seelen UI (753,2 MB), catat di `docs/PROGRESS.md`.

---

## Ditunda / Backlog (`Later`)

- Multi-monitor (topbar & dock per layar).
- Efek blur / akrilik (bila memungkinkan tanpa membebani RAM renderer `software`).
- Set ikon aplikasi lengkap / fallback open-source lintas pengguna (D54).

---

## Ringkasan tahap selesai (`v0.1.0` – `v0.1.9`)

Detail riwayat perubahan tiap versi ada di [`CHANGELOG.md`](../CHANGELOG.md).

| Tahap | Cakupan | Versi | Catatan ukur / hasil uji |
|---|---|---|---|
| **Tahap 0** | Fondasi, toolchain MSVC, renderer `software` (D16) | — | Hello window `software`: Private **3,8 MB** (vs femtovg 31,8 MB). |
| **Tahap 1** | Bar atas appbar, jam/CPU/RAM, pintasan sistem | `0.1.0` | Lulus uji 24 Des 2026 — Private **3,4 MB**. |
| **Tahap 2** | Launcher `Alt+Space`, `.lnk`, `--build-cache` (`apps.cache`, D20), tombol daya | `0.1.0` | Lulus uji 24 Des 2026 — Private **11,1 MB** idle, **11,3 MB** setelah 10× buka-tutup. |
| **Tahap 3** | Dock pil bawah, pin, pemantauan jendela `SetWinEventHook`, Recycle Bin | `0.1.1`–`0.1.3` | Lulus uji bertahap; pembaruan otomatis awal ditambahkan di `0.1.2`. |
| **Tahap 3.5** | Installer Inno Setup per-pengguna, uninstaller, `Local\MashellQuit`, update konfirmasi (D39–D43) | `0.1.4` | Lulus uji 29 Des 2026 (pasang, update, uninstall bersih). |
| **Tahap 3b–3d** | Minimalkan klik ulang, pisah PWA (`AppUserModelID`), menu klik kanan & `pins.toml` (D45), auto-hide/intellihide & fullscreen (D47), sinyal Wi-Fi, volume dinamis, menu profil (D53), Pengaturan *lazy* (D52) | `0.1.5`–`0.1.9` | Lulus uji hingga `0.1.9` (30 Des 2026). |
