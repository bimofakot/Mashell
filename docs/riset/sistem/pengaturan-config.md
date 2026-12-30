# Pengaturan & Skema Config — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D37, D45, D47, D52, Q21

## 1. Ringkasan

Konfigurasi Mashell disimpan di `%APPDATA%\Mashell\config.toml` dan `%APPDATA%\Mashell\pins.toml` (D45). Sejak v0.1.9, jendela GUI Pengaturan Slint dibuat secara *lazy* + `hide()` (D52) dan sudah menulis langsung `topbar_hide_fullscreen`, `check_updates`, serta `dock_mode` ke `config.toml`. Dokumen ini merangkum skema kunci, pemuatan ulang (*live reload*) tanpa restart, dan rencana perluasan pengaturan Tahap 4–5.

## 2. Skema kunci `config.toml` saat ini & rencana

| Kunci | Tipe / Nilai | Bawaan | Status |
|---|---|---|---|
| `dock_mode` | `"intellihide"` \| `"always"` \| `"auto_hide"` | `"intellihide"` | Aktif (v0.1.7, GUI v0.1.9) |
| `topbar_hide_fullscreen` | `bool` | `true` | Aktif (v0.1.8, GUI v0.1.9) |
| `check_updates` | `bool` | `true` | Aktif (v0.1.2, GUI v0.1.9) |
| `autostart` | `bool` | `false` | Rencana Tahap 5 (D27, opt-in) |
| `hide_windows_taskbar` | `bool` | `false` | Rencana Tahap 5 (D26, selalu pulih saat keluar) |
| `accent_color` | hex string (mis. `"#8b5cf6"`) | `"#8b5cf6"` | Rencana Tahap 4 (tema warna) |

## 3. Jebakan & standar teknis

- **Penulisan aman:** `upsert_top_level_key` (v0.1.9) menjaga komentar dan tabel `[[pin]]` di bawahnya. Tetap pertahankan penulisan atomik/bersih agar file tidak korup jika proses mati mendadak.
- **Live reload vs restart:** saat ini perubahan di GUI Pengaturan menampilkan catatan *"Berlaku setelah mulai ulang Mashell"*. Untuk pengalaman standar aplikasi modern, tambahkan callback pembaruan state langsung (`dock::set_mode(...)`, `bar_state.set_hide_fullscreen(...)`) sehingga perubahan terasa instan tanpa restart.
- **Pemisahan `pins.toml`:** jangan mencampur daftar pin dinamis (hasil klik kanan dock/launcher) ke `config.toml` agar `config.toml` tetap bersih untuk preferensi pengguna.
- **Validasi:** setiap nilai yang dibaca dari disk wajib memiliki fallback aman (`unwrap_or_default`) agar edit manual yang salah ketik tidak membuat Mashell gagal start.
