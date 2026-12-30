# docs/riset — Indeks bahan riset

Bahan riset, **bukan keputusan** (keputusan tetap di `../DECISIONS.md`). Disusun 27–30 Des 2026; seluruh file dipecah per subfolder dan dirampingkan (≤ 118 baris/file) agar hemat kuota. Indeks disinkronkan ke **v0.1.9 (`b1425e2`)**.

> **Aturan hemat kuota:** baca **hanya satu file spesifik** yang dibutuhkan, jangan membaca satu folder penuh.

## Cara pakai
- Prioritas: `P1` standar, `P2` umum, `P3` pemanis, `X` sengaja tidak dikerjakan.
- Penanda `[perlu uji]` dan `[belum terverifikasi]` belum boleh dianggap fakta.

## Struktur folder & status (v0.1.9)

| Folder / File | Awalan | Baris | Terkait | Status |
|---|---|---|---|---|
| **dock/** | | | | |
| `dock/dock-peta.md` | DOCK | 98 | Tahap 3b–3e | Ringkasan & peta perilaku inti dock |
| `dock/dock-checklist.md` | DOCK | 108 | Tahap 3b–3e | Daftar periksa perilaku dock |
| `dock/dock-teknis.md` | DOCK | 87 | Tahap 3b–3e | API Win32, jebakan, dan sumber |
| `dock/dock-pratinjau-thumbnail.md` | THUMB | 100 | Tahap 4+ | Belum |
| `dock/dock-menu-jumplist-lencana.md` | MENU | 103 | Tahap 3c+ | Menu klik kanan dasar selesai (v0.1.7); jump list/lencana belum |
| `dock/musik-media.md` | MEDIA | 36 | Tahap 4 | Riset selesai (SMTC `Windows.Media.Control`) |
| **bar/** | | | | |
| `bar/bar-atas.md` | BAR | 101 | D50, D53 | Fullscreen hide, menu profil (D53), fallback nama PC (D50) selesai (v0.1.9) |
| `bar/kontrol-sistem.md` | SYS | 118 | D51 | Wi-Fi 0–3 bar & ikon volume dinamis COM selesai (v0.1.8–v0.1.9); flyout belum |
| `bar/tray-sistem.md` | TRAY | 41 | D51 | Riset selesai (hibrid `Shell_TrayWnd` `SW_HIDE` + `ToolbarWindow32` / UIA) |
| `bar/notifikasi.md` | NOTIF | 40 | D51 | Riset selesai (`UserNotificationListener` + flyout gabungan lazy) |
| **launcher/** | | | | |
| `launcher/launcher.md` | LAUN | 95 | D54 | Launcher dasar selesai; pin default & selalu kembali ke pin (D54) belum |
| `launcher/ikon-cache-thumbnail.md` | ICON | 90 | Tahap 2+ | Cache ikon proses anak selesai; ikon fallback lintas pengguna ditunda |
| **ui/** | | | | |
| `ui/slint-rendering-windows.md` | SLINT | 61 | Tahap 0+ | Renderer software aktif (D16) |
| `ui/animasi.md` | ANIM | 63 | Tahap 4 | Belum |
| `ui/tema-aksesibilitas-bahasa.md` | A11Y | 63 | Tahap 4 | Belum |
| **sistem/** | | | | |
| `sistem/performa-ram-startup.md` | PERF | 71 | Semua | Acuan ukur `scripts/measure.ps1` |
| `sistem/pengaturan-config.md` | CONF | 36 | D52 | Riset selesai; GUI Pengaturan dasar aktif di v0.1.9 |
| `sistem/ketahanan-shell.md` | RESI | 38 | D26 | Riset selesai (pulih taskbar, `TaskbarCreated`, DPI/sleep) |
| `sistem/autostart-installer-pembaruan.md` | DIST | 37 | D27/D35 | Riset selesai (autostart `HKCU\...\Run` opt-in, Inno Setup) |
| `sistem/keamanan-diagnostik.md` | DIAG | 31 | Tahap 5 | Riset selesai (rotasi log 1 MB, privasi, rantai pasokan) |
| **referensi/** | | | | |
| `referensi/seelen-peta.md` | SEELEN | 100 | Pembanding | Ringkasan & peta fitur (bagian 1) |
| `referensi/seelen-peta-2.md` | SEELEN | 92 | Pembanding | Peta fitur & nilai bawaan (bagian 2) |
| `referensi/seelen-checklist.md` | SEELEN | 75 | Pembanding | Daftar periksa pembanding |
| `referensi/seelen-teknis.md` | SEELEN | 61 | Pembanding | API, jebakan, dan sumber |
| `referensi/perbandingan-peta.md` | BAND | 78 | Pembanding | Ringkasan & tabel shell lain |
| `referensi/perbandingan-checklist.md` | BAND | 84 | Pembanding | Daftar periksa pembanding |
| `referensi/perbandingan-teknis.md` | BAND | 48 | Pembanding | API, jebakan, dan sumber |
