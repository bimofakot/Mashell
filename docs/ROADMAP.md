# ROADMAP.md

Tanda: `[x]` selesai dan teruji, `[~]` kode ada / menunggu uji, `[ ]` belum dikerjakan.

Aturan kerja:
- **1 PR per versi** dengan commit atomik terpisah per fitur (D49). Setiap rilis selesai, rapikan dokumen ini (pindahkan yang selesai ke ringkasan bawah dan perbarui target rilis aktif).
- **Anggaran RAM:** target total Mashell (bar + launcher + dock) **< 80 MB** (pembanding Seelen UI = 753,2 MB). Angka fakta wajib diukur dengan `scripts/measure.ps1` (kolom `Private_MB`) dan dicatat di `docs/PROGRESS.md`.

---

## Sedang berjalan (`Now`) — Target `v0.1.12`

Fokus pada perapian pasca-rilis `v0.1.11`, finalisasi gaya logo (Q14), audit RAM, serta verifikasi pembaruan otomatis langsung.

- [ ] **Finalisasi gaya logo (Q14, D29):** putuskan pilihan logo dari `assets/` (`logo-1-shell.svg`, `logo-2-monogram.svg`, `logo-3-layers.svg`), ekspor ke `.ico` multi-ukuran final, dan selaraskan warna aksen pil "Update X" (D53).
- [ ] **Verifikasi pembaruan di lapangan (D41):** uji alur deteksi, unduh, dan pasang pembaruan otomatis dari instalasi `v0.1.11` saat rilis `v0.1.12` terbit.
- [ ] **Audit RAM & performa:** ukur ulang dengan `scripts/measure.ps1` pada kondisi rilis harian (bar + launcher + dock + tray + SMTC), catat hasil di `docs/PROGRESS.md`.

---

## Rencana berikutnya (`Next`)

### Tahap 4 (lanjutan) — Musik, Tema & Polesan (`v0.1.x` / menuju `v0.2.0`)

- [x] **Widget musik di dock:** judul, sampul, sebelumnya/jeda/berikutnya lewat `Windows.Media.Control` (D13). *(Selesai di `v0.1.11`)*
- [x] **Animasi ringan:** transisi halus tanpa timer animasi saat idle (`120ms`). *(Selesai di `v0.1.11`)*
- [x] **Tema warna & Pengaturan lengkap (D52):** tema warna lewat `config.toml`; jendela GUI Pengaturan Mashell mengelola kunci ketahanan (D37), autostart (D27), cek pembaruan (D41), dan mode dock. *(Selesai di `v0.1.11`)*

### Tahap 3e — Realtime & Ketahanan (opsional, D37)

- [x] **Recycle Bin realtime (D48):** `SHChangeNotifyRegister` ke jendela pesan tersembunyi + polling cadangan 60 detik, serta pemisahan jendela Recycle Bin dari File Explorer di dock. *(Selesai di `v0.1.7` / `v0.1.11`)*
- [x] **Ketahanan appbar & DPI (D37):** `TaskbarCreated`, `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `PBT_APMRESUMEAUTOMATIC`, naikkan topmost, dan tangani perubahan resolusi/DPI. *(Selesai di `v0.1.11`)*

### Tahap 5 — Pemakaian Harian (`v0.2.0` / menuju `v1.0.0`)

Syarat masuk: system tray & flyout (`D51`) sudah stabil agar pengguna tidak kehilangan kontrol saat taskbar Windows disembunyikan.

- [x] **Sembunyikan taskbar Windows penuh (D26):** sembunyikan `Shell_TrayWnd` & `Shell_SecondaryTrayWnd` dengan pemulihan wajib saat keluar normal, panic, `Ctrl+Alt+Q`, `--restore-taskbar`, dan `TaskbarCreated`. *(Selesai di `v0.1.11`)*
- [x] **Autostart opt-in (D27):** atur `HKCU\...\Run` lewat `config.toml` (`autostart = true`) dan `--autostart on/off`. *(Selesai di `v0.1.11`)*
- [x] **Lepas tombol `×` di topbar:** setelah jalur keluar lewat menu profil (D53) & `Ctrl+Alt+Q` (D17) teruji stabil. *(Selesai di `v0.1.11`)*
- [~] **Logo & ikon aplikasi (D29, Q14, D53):** sematkan `.ico` multi-ukuran dan `VersionInfo` lewat `build.rs` *(selesai di `v0.1.11`)*; pemilihan gaya logo final (Q14) berjalan di `v0.1.12`.
- [~] **Verifikasi pembaruan (D41):** cek tiap 1 jam, retry cepat, dan tombol cek manual *(selesai di `v0.1.11`)*; verifikasi pembaruan live menunggu rilis berikutnya.
- [ ] **Audit RAM akhir:** ukur ulang dengan `scripts/measure.ps1`, bandingkan dengan Seelen UI (753,2 MB), catat di `docs/PROGRESS.md`.

---

## Ditunda / Backlog (`Later`)

- Multi-monitor (topbar & dock per layar).
- Efek blur / akrilik (bila memungkinkan tanpa membebani RAM renderer `software`).
- Set ikon aplikasi lengkap / fallback open-source lintas pengguna (D54).

---

## Ringkasan tahap selesai (`v0.1.0` – `v0.1.11`)

Detail riwayat perubahan tiap versi ada di [`CHANGELOG.md`](../CHANGELOG.md).

| Tahap | Cakupan | Versi | Catatan ukur / hasil uji |
|---|---|---|---|
| **Tahap 0** | Fondasi, toolchain MSVC, renderer `software` (D16) | — | Hello window `software`: Private **3,8 MB** (vs femtovg 31,8 MB). |
| **Tahap 1** | Bar atas appbar, jam/CPU/RAM, pintasan sistem | `0.1.0` | Lulus uji 24 Des 2026 — Private **3,4 MB**. |
| **Tahap 2** | Launcher `Alt+Space`, `.lnk`, `--build-cache` (`apps.cache`, D20), tombol daya | `0.1.0` | Lulus uji 24 Des 2026 — Private **11,1 MB** idle, **11,3 MB** setelah 10× buka-tutup. |
| **Tahap 3** | Dock pil bawah, pin, pemantauan jendela `SetWinEventHook`, Recycle Bin | `0.1.1`–`0.1.3` | Lulus uji bertahap; pembaruan otomatis awal ditambahkan di `0.1.2`. |
| **Tahap 3.5** | Installer Inno Setup per-pengguna, uninstaller, `Local\MashellQuit`, update konfirmasi (D39–D43) | `0.1.4` | Lulus uji 29 Des 2026 (pasang, update, uninstall bersih). |
| **Tahap 3b–3d** | Minimalkan klik ulang, pisah PWA (`AppUserModelID`), menu klik kanan & `pins.toml` (D45), auto-hide/intellihide & fullscreen (D47), sinyal Wi-Fi, volume dinamis, menu profil (D53), Pengaturan *lazy* (D52) | `0.1.5`–`0.1.9` | Lulus uji hingga `0.1.9` (30 Des 2026). |
| **Tahap 4 (bagian 1)** | Foto profil asli (D50), pin default & menu klik kanan launcher (D54), flyout topbar (D51), ganti instance otomatis | `0.1.10` | Lulus uji manual & siap merge (31 Des 2026). |
| **Tahap 3e, 4 lanjutan & 5 (awal)** | Recycle Bin realtime & ketahanan appbar/DPI (D37/D48), widget musik SMTC (D13), tema warna live, Pengaturan lengkap, autostart (D27), taskbar hide/restore (D26), system tray minimal (D51), VersionInfo + `.ico` (D29), perbaikan cek update | `0.1.11` | Lulus uji manual (31 Des 2026); perbaikan lanjutan & Q14 menyusul di `v0.1.12+`. |
