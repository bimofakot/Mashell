<div align="center">

# Mashell

**Bar atas, launcher, dan dock ringan untuk Windows 10 — tanpa webview.**

[![CI](https://github.com/bimofakot/Mashell/actions/workflows/ci.yml/badge.svg)](https://github.com/bimofakot/Mashell/actions/workflows/ci.yml)
[![Rilis](https://img.shields.io/github/v/release/bimofakot/Mashell?style=flat-square&label=rilis)](https://github.com/bimofakot/Mashell/releases/latest)
[![Lisensi](https://img.shields.io/github/license/bimofakot/Mashell?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Windows-10%20LTSC-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/bimofakot/Mashell/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-Slint-DEA584?style=flat-square&logo=rust&logoColor=black)](https://slint.dev)

[**Fitur**](#-fitur) · [**Instalasi**](#-instalasi) · [**Pintasan**](#-pintasan) · [**Build**](#-build) · [**Dokumentasi**](#-dokumentasi)

<br>

<img src="docs/reference/screenshot-target.webp" alt="Referensi tampilan target Mashell" width="88%">

<sub><em>Referensi tampilan target antarmuka (bukan tangkapan layar akhir).</em></sub>

</div>

---

## ⚡ Kenapa Mashell?

Dirancang khusus untuk PC Windows 10 dengan sumber daya terbatas — menghadirkan antarmuka desktop yang cepat, bersih, dan hemat memori tanpa beban *runtime* browser.

| Prinsip | Keterangan |
|---|---|
| **Tanpa webview** | Rust + Slint *software renderer* — tanpa Electron, Tauri, WebView2, atau Chromium |
| **Tanpa admin** | Berjalan per-pengguna; tidak mengganti `explorer.exe` |
| **Aman** | Selalu melepas *AppBar* (`ABM_REMOVE`) saat keluar normal maupun darurat |
| **Terverifikasi** | Pembaruan GitHub lewat HTTPS + checksum **SHA-256** (hanya atas persetujuan) |

---

## ✨ Fitur

- **Bar Atas** — AppBar, jam/CPU/RAM, Wi-Fi, volume, flyout cepat, profil akun & daya, auto-hide fullscreen.
- **Launcher (`Alt+Space`)** — scan Start Menu terpisah (`apps.cache`), pencarian instan, pin & menu klik kanan.
- **Dock** — `SetWinEventHook` real-time, grouping exe/PWA, `intellihide` / `auto_hide` / `always`, Recycle Bin.
- **Pengaturan** — GUI *lazy-load*, `config.toml` + `pins.toml` terpisah.

---

## 📦 Instalasi

Unduh dari **[Releases](https://github.com/bimofakot/Mashell/releases/latest)** — jalankan **`Mashell-Setup.exe`** (tanpa admin, terpasang di `%LOCALAPPDATA%\Programs\Mashell`).

<details>
<summary>Portable, verifikasi SHA-256 & uninstall</summary>

- **Portable:** unduh `mashell.exe` + `.sha256`, letakkan di folder non-`Program Files`, lalu jalankan.
- **Verifikasi (PowerShell):**
  ```powershell
  (Get-FileHash .\mashell.exe -Algorithm SHA256).Hash -eq ((Get-Content .\mashell.exe.sha256).Split(' ')[0]).ToUpper()
  ```
- **Uninstall:** via **Settings → Apps** (installer) atau hapus `mashell.exe` (portable). Data di `%APPDATA%\Mashell` & `%LOCALAPPDATA%\Mashell`.

</details>

---

## ⌨️ Pintasan

| Aksi | Tombol / Klik |
|---|---|
| Buka / tutup Launcher | `Alt+Space` atau klik **Apps Menu** |
| Tutup Launcher | `Esc` atau klik di luar jendela |
| Pin / Unpin / Tutup app | Klik kanan ikon di dock atau launcher |
| Menu Profil & Pengaturan | Klik foto/nama profil di bar atas |
| Keluar darurat | **`Ctrl+Alt+Q`** *(melepas AppBar dengan aman)* |

<details>
<summary>Konfigurasi (`%APPDATA%\Mashell\config.toml`)</summary>

```toml
check_updates = true
dock_mode = "intellihide"        # "intellihide" | "always" | "auto_hide"
topbar_hide_fullscreen = true
```

Pin dari UI disimpan terpisah di `%APPDATA%\Mashell\pins.toml`.

</details>

---

## 🛠️ Build

Prasyarat: **Rust 1.85+** (`x86_64-pc-windows-msvc`) & **VS Build Tools** (C++ + Windows SDK).

```powershell
git clone https://github.com/bimofakot/Mashell.git
cd Mashell
cargo run --release
```

Cek CI lokal: `cargo fmt --all -- --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked`  
Ukur RAM: `pwsh scripts/measure.ps1`

<details>
<summary>Struktur proyek</summary>

```text
Mashell/
├── .github/     # CI/Release, Dependabot, template, CONTRIBUTING, SECURITY, CODE_OF_CONDUCT
├── docs/        # Arsitektur, roadmap, keputusan, spesifikasi UI, riset
├── installer/   # Skrip Inno Setup
├── scripts/     # Skrip ukur RAM (measure.ps1) & utilitas CI
├── src/         # Kode Rust (win/ = pembungkus Win32 & unsafe)
└── ui/          # Antarmuka Slint
```

</details>

---

## 📚 Dokumentasi

[Roadmap](docs/ROADMAP.md) · [Changelog](CHANGELOG.md) · [Arsitektur](docs/ARCHITECTURE.md) · [Keputusan](docs/DECISIONS.md) · [Kontribusi](.github/CONTRIBUTING.md) · [Kode Etik](.github/CODE_OF_CONDUCT.md) · [Keamanan](.github/SECURITY.md)

---

## 🙏 Kredit

Dibangun dengan [**Slint**](https://github.com/slint-ui/slint) dan [**windows-rs**](https://github.com/microsoft/windows-rs).  
Terinspirasi oleh [**Seelen UI**](https://github.com/eythaann/Seelen-UI) · [**YASB**](https://github.com/amnweb/yasb) · [**GlazeWM**](https://github.com/glzr-io/glazewm) · [**Zebar**](https://github.com/glzr-io/zebar) · [**komorebi**](https://github.com/LGUG2Z/komorebi)

---

<div align="center">

Copyright © 2026 **massbimdev** · Lisensi [**GPL-3.0-only**](LICENSE)

</div>
