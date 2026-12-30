# Mashell

[![CI](https://github.com/bimofakot/Mashell/actions/workflows/ci.yml/badge.svg)](https://github.com/bimofakot/Mashell/actions/workflows/ci.yml)
[![Rilis](https://img.shields.io/github/v/release/bimofakot/Mashell?label=rilis)](https://github.com/bimofakot/Mashell/releases/latest)
[![Lisensi](https://img.shields.io/github/license/bimofakot/Mashell)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010-0078d4)](#persyaratan)
[![Rust](https://img.shields.io/badge/Rust-tanpa%20webview-dea584)](https://www.rust-lang.org/)

Shell desktop ringan untuk Windows 10 (bar atas, launcher aplikasi, dan dock) yang ditulis dengan **Rust** dan **Slint** — **tanpa WebView2, Electron, atau Chromium**. Dirancang untuk PC ber-RAM terbatas sebagai alternatif ringan dari shell desktop berbasis webview.

![Referensi tampilan target](docs/reference/screenshot-target.webp)

*Gambar referensi target antarmuka (bukan tangkapan layar Mashell). Bar atas, launcher, dock, menu profil, dan jendela pengaturan sudah berjalan; system tray minimal, widget musik, dan penyembunyian taskbar penuh sedang dikerjakan bertahap.*

---

## Fitur Utama

- **Bar Atas (*AppBar*):** mencadangkan ruang layar di tepi atas, menampilkan tombol **Apps Menu**, pemantau **CPU% / RAM / tanggal & jam**, indikator **Wi-Fi** (kekuatan sinyal aktual) dan **volume**, pintasan panel Windows, menu profil akun (foto profil/inisial + daya & kontrol sesi), serta pil notifikasi pembaruan. Otomatis sembunyi saat aplikasi layar penuh aktif.
- **Launcher Aplikasi (`Alt+Space`):** memindai shortcut Start Menu secara terpisah di proses anak (`apps.cache`), pencarian ketik langsung, navigasi keyboard & mouse, footer profil pengguna, serta tombol daya (kunci, tidur, restart, matikan).
- **Dock:** pil mengambang di bawah layar dengan pemantauan jendela *real-time* (`SetWinEventHook`), pengelompokan per aplikasi & pemisahan PWA (`AppUserModelID`), mode visibilitas `intellihide` / `auto_hide` / `always`, menu klik kanan native (Pin/Unpin, Buka jendela baru, Tutup), dan ikon Recycle Bin.
- **Pengaturan & Pembaruan Aman:** jendela GUI Pengaturan (*lazy-load* agar RAM idle tetap irit), konfigurasi berbasis TOML (`config.toml` & `pins.toml`), serta pengecekan rilis GitHub terverifikasi SHA-256 yang hanya mengunduh dan memasang setelah persetujuan pengguna.

---

## Efisiensi RAM

Pengganti shell berbasis webview memakan memori besar bahkan saat idle. Pada PC pengembang (Asus AIO V222UA, RAM 8 GB, Windows 10 LTSC 21H2), Seelen UI terukur memakai **753,2 MB** RAM (**627,1 MB** di antaranya berasal dari proses WebView2).

| Modul / Pengukuran | Seelen UI | Mashell (terukur `v0.1.0`–`v0.1.1`) |
|---|---|---|
| Bar atas | Termasuk total | **3,4 MB** |
| Bar atas + Launcher | 753,2 MB (semua modul) | **11,1–11,3 MB** (setelah 10× buka-tutup) |

> **Catatan metodologi:** angka diukur sebagai *Private Bytes* (`Private_MB`) melalui [`scripts/measure.ps1`](scripts/measure.ps1) pada satu mesin. Angka dasar di atas berasal dari pengukuran Tahap 1–2 (`v0.1.0`–`v0.1.1`); pengukuran ulang lengkap setelah penambahan dock dan modul baru dijadwalkan pada audit RAM Tahap 5. Perbandingan juga tidak *apples-to-apples* karena cakupan fitur berbeda.

---

## Status Proyek

| Komponen | Status | Catatan |
|---|---|---|
| Bar atas (*appbar*, jam/CPU/RAM, sinyal Wi-Fi, volume, sembunyi saat fullscreen) | **Berjalan** | Sejak `v0.1.0`, disempurnakan hingga `v0.1.9` |
| Launcher (`Alt+Space`, `apps.cache`, pencarian, menu daya, foto profil) | **Berjalan** | Pin default & tampilan awal pin dikerjakan di `v0.1.10` |
| Dock (pin, klik kanan, pengelompokan exe/PWA, `intellihide`, Recycle Bin) | **Berjalan** | Recycle Bin *real-time* & ketahanan di Tahap 3e |
| Menu profil & Pengaturan Mashell (GUI Slint *lazy*) | **Berjalan** | Ditambahkan di `v0.1.9` |
| System tray minimal & flyout topbar buatan sendiri | **Sedang dikerjakan** | Target `v0.1.10` (`D51`) |
| Widget musik (`Windows.Media.Control`) & tema `config.toml` | **Direncanakan** | Tahap 4 lanjutan |
| Sembunyikan taskbar Windows penuh, autostart opt-in, ikon aplikasi | **Direncanakan** | Tahap 5 (setelah tray & flyout siap) |

Detail peta jalan per versi ada di [`docs/ROADMAP.md`](docs/ROADMAP.md) dan riwayat rilis di [`CHANGELOG.md`](CHANGELOG.md).

---

## Persyaratan

- **OS:** Windows 10 (dikembangkan dan diuji pada Windows 10 Enterprise LTSC 21H2, build `19044`).
- **Hak akses:** tidak memerlukan hak Administrator (berjalan per-pengguna).
- **Jaringan:** satu-satunya lalu lintas jaringan adalah cek pembaruan berkala ke `api.github.com` / rilis GitHub via HTTPS (dapat dinonaktifkan).

---

## Instalasi

Tersedia dua paket distribusi di halaman [Releases](https://github.com/bimofakot/Mashell/releases/latest), keduanya tanpa hak admin dan disertai berkas checksum `.sha256`.

### 1. Installer (Direkomendasikan)

1. Unduh `Mashell-Setup.exe` (dan opsional `Mashell-Setup.exe.sha256`) dari halaman [Releases](https://github.com/bimofakot/Mashell/releases/latest).
2. Jalankan installer. Aplikasi dipasang ke `%LOCALAPPDATA%\Programs\Mashell` dengan opsi autostart saat masuk Windows (bawaan nonaktif) dan entri di *Apps & Features*.
3. Untuk mencopot pemasangan, gunakan **Settings → Apps**, atau jalankan uninstaller bawaan. Data pengguna (`config.toml`, `pins.toml`, log) dipertahankan secara default kecuali Anda memilih menghapusnya saat diminta.

### 2. Portable

1. Unduh `mashell.exe` dan `mashell.exe.sha256` dari rilis terbaru.
2. *(Opsional)* Verifikasi integritas SHA-256 di PowerShell (hasil harus `True`):

   ```powershell
   $hash = (Get-FileHash .\mashell.exe -Algorithm SHA256).Hash
   $hash -eq ((Get-Content .\mashell.exe.sha256).Split(' ')[0]).ToUpper()
   ```

3. Letakkan `mashell.exe` di folder yang dapat ditulisi pengguna biasa (misalnya `C:\Apps\Mashell`, **hindari** `C:\Program Files`) lalu jalankan.
4. *(Disarankan sementara)* Atur taskbar Windows ke **sembunyi otomatis** di *Settings → Personalization → Taskbar* agar tidak bertumpuk dengan dock hingga fitur penyembunyian taskbar penuh (Tahap 5) dirilis.

> **Mencopot versi portable:** keluar dari Mashell, hapus `mashell.exe` (beserta pintasan `shell:startup` bila dibuat), lalu hapus `%LOCALAPPDATA%\Mashell` dan `%APPDATA%\Mashell` jika ingin membersihkan data.

---

## Pemakaian

| Aksi | Cara |
|---|---|
| Buka / tutup Launcher | Klik **Apps Menu** di bar atau tekan **Alt+Space** |
| Cari & jalankan aplikasi | Langsung ketik saat launcher terbuka, lalu **Enter** atau klik |
| Tutup Launcher | Tekan **Esc** atau klik di luar jendela launcher |
| Buka jendela / alihkan / minimize lewat Dock | Klik ikon aplikasi di dock (klik ulang aplikasi aktif akan me-minimize) |
| Pin / Unpin / Tutup aplikasi di Dock | Klik kanan ikon aplikasi di dock |
| Menu Profil, Pengaturan & Daya | Klik nama/foto profil di bar atas, atau tombol daya di launcher |
| Keluar rapi dari Mashell | Menu profil → **Keluar Mashell**, tombol **×** di kiri bar, `mashell.exe --quit`, atau hotkey darurat **Ctrl+Alt+Q** |

> **Keluar darurat:** jika UI tidak merespons atau ruang layar terasa tertahan, tekan **Ctrl+Alt+Q** (berjalan di thread hotkey terpisah) untuk menutup Mashell dengan rapi dan melepas *AppBar* (`ABM_REMOVE`).

---

## Konfigurasi

Mashell menyimpan preferensi pengguna di `%APPDATA%\Mashell\config.toml` dan pin hasil klik UI di `%APPDATA%\Mashell\pins.toml`.

Contoh `%APPDATA%\Mashell\config.toml` (opsi tingkat atas wajib berada sebelum tabel `[[pin]]` pertama):

```toml
check_updates = true
dock_mode = "intellihide"        # "intellihide" | "always" | "auto_hide"
topbar_hide_fullscreen = true

[[pin]]
name = "File Explorer"
target = "explorer.exe"

[[pin]]
name = "Command Prompt"
target = "cmd.exe"
```

- Sebagian opsi (`dock_mode`, `topbar_hide_fullscreen`, `check_updates`) juga dapat diubah langsung dari jendela **Pengaturan Mashell** (klik profil → *Pengaturan Mashell*).
- Saat Anda melakukan *Pin / Unpin* dari menu klik kanan di dock, perubahan disimpan ke `pins.toml` (`dock_managed = true`) sehingga `config.toml` dan komentar manual Anda tidak tertimpa.

---

## Pembaruan Otomatis (Dengan Konfirmasi)

Mashell memeriksa rilis stabil terbaru di GitHub ~15 detik setelah mulai, lalu sekali setiap 24 jam. Tidak ada berkas yang diunduh atau dipasang secara diam-diam:

1. Jika versi baru tersedia, pil **Update X: unduh** muncul di bar atas.
2. Klik pil tersebut untuk mengunduh lewat `curl.exe` bawaan Windows (HTTPS) dan memverifikasi checksum SHA-256.
3. Klik konfirmasi pemasangan (**Tutup & Pasang Sekarang** untuk installer, atau **Tutup & Perbarui** untuk portable) agar Mashell keluar rapi, memperbarui biner, dan dimulai ulang.

---

## Pengembangan & Build dari Sumber

### Prasyarat

- **Rust** `1.85` atau lebih baru (`rustup`, target `x86_64-pc-windows-msvc`).
- **Visual Studio Build Tools** dengan workload *Desktop development with C++* (beserta Windows SDK).

### Menjalankan & Memeriksa

```powershell
git clone https://github.com/bimofakot/Mashell.git
cd Mashell
cargo run --release
```

Pemeriksaan standar sebelum membuka PR (setara dengan pipeline CI):

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

Untuk mengukur konsumsi memori proses yang sedang berjalan, jalankan `pwsh scripts/measure.ps1` dan perhatikan kolom `Private_MB`.

### Argumen CLI

- `mashell.exe --quit` — mengirim sinyal keluar rapi (`Local\MashellQuit`) ke instance yang sedang berjalan.
- `mashell.exe --build-cache` — mode proses anak untuk memindai shortcut Start Menu dan ikon pin lalu keluar.
- `mashell.exe --debug-windows` — diagnostik pemantauan jendela ke log selama 30 detik.

---

## Struktur Proyek & Data Runtime

```text
Mashell/
├── src/                 # Kode Rust inti (bar, launcher, dock, settings, update, config)
│   └── win/             # Seluruh pembungkus Win32 API & unsafe (appbar, hook, shell, audio, wifi)
├── ui/                  # Antarmuka deklaratif Slint (bar, launcher, dock, settings)
├── installer/           # Skrip Inno Setup (mashell.iss)
├── scripts/             # Skrip pengukuran RAM (measure.ps1) dan utilitas CI
├── docs/                # Arsitektur, roadmap, keputusan, riset, dan log
└── .github/             # Workflow CI/Release, Dependabot, dan template PR/Issue
```

| Berkas / Folder Data | Fungsi |
|---|---|
| `%APPDATA%\Mashell\config.toml` | Konfigurasi manual & pengaturan dasar |
| `%APPDATA%\Mashell\pins.toml` | Daftar pin dock & launcher yang dikelola dari UI |
| `%LOCALAPPDATA%\Mashell\mashell.log` | Log aplikasi (dipotong otomatis di atas 256 KB) |
| `%LOCALAPPDATA%\Mashell\apps.cache` & `pins.cache` | Cache biner daftar aplikasi dan ikon (disegarkan per 6 jam) |

---

## Dokumentasi

| Dokumen | Deskripsi |
|---|---|
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Peta jalan aktif per versi, target berikutnya, dan ringkasan tahap selesai |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Rancangan teknis dan pemisahan modul UI / Win32 |
| [`docs/DECISIONS.md`](docs/DECISIONS.md) | Keputusan arsitektur & produk aktif (arsip sejarah di [`docs/DECISIONS-ARCHIVE.md`](docs/DECISIONS-ARCHIVE.md)) |
| [`docs/UI-SPEC.md`](docs/UI-SPEC.md) | Spesifikasi visual antarmuka |
| [`docs/PROGRESS.md`](docs/PROGRESS.md) | Status pekerjaan terkini dan langkah berikutnya |
| [`docs/LOG.md`](docs/LOG.md) | Arsip catatan sesi dan riwayat uji |
| [`docs/GITHUB-SETUP.md`](docs/GITHUB-SETUP.md) | Panduan konfigurasi repositori dan proteksi branch GitHub |
| [`AGENTS.md`](AGENTS.md) | Aturan kerja dan disiplin pengembangan untuk AI & kontributor |

---

## Berkontribusi & Keamanan

Kontribusi sangat terbuka — silakan baca [`CONTRIBUTING.md`](CONTRIBUTING.md) dan [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) terlebih dahulu.
Untuk pelaporan celah keamanan, lihat [`SECURITY.md`](SECURITY.md).

## Lisensi

Didistribusikan di bawah lisensi **[GPL-3.0-only](LICENSE)**. Mashell menggunakan [Slint](https://slint.dev) di bawah lisensi GPLv3; dependensi lain mengikuti lisensinya masing-masing.

## Kredit

Dibangun dengan [Slint](https://slint.dev) dan [windows-rs](https://github.com/microsoft/windows-rs). Terinspirasi oleh Seelen UI, YASB, GlazeWM, Zebar, dan komorebi.
