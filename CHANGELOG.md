# Catatan perubahan

Semua perubahan penting pada Mashell dicatat di sini. Format mengikuti
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) dan penomoran versi mengikuti
[Semantic Versioning](https://semver.org/).

## Cara menaikkan versi

Selama versi masih 0.x, kita tidak buru-buru naik. Tidak ada batas angka: `0.1.12` boleh.

| Naik | Kapan |
|---|---|
| PATCH (`0.1.x`) | Perbaikan bug, penyesuaian kecil, tambahan kecil, perubahan dokumen atau CI yang perlu dirilis. Ini kenaikan yang paling sering. |
| MINOR (`0.x.0`) | Hanya bila satu kemampuan besar sudah utuh dan stabil (misalnya dock selesai dan lulus uji), atau ada perubahan yang memutus perilaku/konfigurasi lama. Tidak otomatis per tahap. |
| `1.0.0` | Saat dipakai harian dengan stabil dan format konfigurasi sudah tidak akan berubah sembarangan. |

Langkah merilis: ubah `version` di `Cargo.toml`, jalankan `cargo check` agar `Cargo.lock` ikut berubah,
pindahkan isi `[Belum dirilis]` ke bagian versi baru berikut tanggalnya, lalu commit dan push ke `main`.
Workflow *Release* membuat tag dan GitHub Release otomatis, dengan isi dari bagian versi ini.

## [Belum dirilis]

Rencana: verifikasi pembaruan otomatis langsung dari `v0.1.11` / `v0.1.12` dan polesan lanjutan. Lihat `docs/ROADMAP.md`.

## [0.1.12] - 2027-01-01

### Ditambahkan
- Finalisasi logo Mashell (`assets/logo-3-layers.svg`, Q14) yang diekspor ke `assets/mashell.ico` multi-ukuran dan `assets/mashell-64.png`, dipasang pada ikon jendela (`Bar`, `Launcher`, `Dock`, `SettingsWindow`), header Pengaturan Mashell, serta pil `Apps Menu` di topbar.
- Skrip `scripts/buat-ikon.ps1` untuk membuat `assets/mashell.ico` multi-ukuran (`16, 24, 32, 48, 256 px`) dari gambar (`.svg`, `.png`, `.jpg`, `.webp`, `.bmp`, dll.) secara otomatis maupun interaktif, disertai cadangan berurutan (`.old`, `.old.2`, `.old.3`, dst.).

### Diperbaiki
- Ikon chevron system tray di topbar kini menghadap ke bawah (`\u{E70D}`) dan menu popup tray muncul tepat di bawah topbar (`show_popup_menu_below`) seperti flyout topbar lainnya.

## [0.1.11] - 2026-12-31

### Ditambahkan
- Widget musik di dock berbasis `Windows.Media.Control` (SMTC) di thread pekerja MTA: tampil otomatis saat ada media aktif dengan judul, artis, dan kontrol sebelumnya / putar-jeda / berikutnya (D13).
- Tema warna global (`dark`, `light`, `midnight`, `ocean`) lewat `ui/theme.slint` yang berlaku live di seluruh jendela dan tersimpan di `config.toml`, disertai transisi hover/toggle ringan `120ms`.
- Jendela Pengaturan Mashell diperluas dengan kontrol nyata untuk tema warna, mode dock, sembunyikan topbar saat fullscreen, sembunyikan taskbar Windows penuh (D26), autostart (D27), ketahanan appbar & DPI (D37), cek pembaruan otomatis, serta tombol **"Cek pembaruan"**.
- Sembunyikan taskbar Windows penuh (`Shell_TrayWnd` & `Shell_SecondaryTrayWnd`, D26) dengan pemulihan wajib saat keluar normal, panic hook, `Ctrl+Alt+Q`, dan argumen `--restore-taskbar`.
- Autostart opt-in per-pengguna (D27) lewat `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` via Pengaturan maupun `--autostart on` / `--autostart off`.
- System tray minimal (D51) di topbar: tombol chevron membaca ikon tray aktif dari `ToolbarWindow32` saat diklik dan meneruskan klik ke aplikasi tray.
- Ketahanan appbar & DPI (D37) lewat jendela pantau broadcast (`TaskbarCreated`, `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `PBT_APMRESUMEAUTOMATIC`).
- Metadata Windows Properties (`VersionInfo`: `FileDescription`, `ProductName`, `FileVersion`, `ProductVersion`, `LegalCopyright`, `CompanyName`, `OriginalFilename`, `InternalName`) dan ikon `.ico` multi-ukuran disematkan lewat `winresource` di `build.rs` (D29).

### Diubah
- Tombol `×` di kiri topbar dilepas; jalur keluar memakai menu profil atau `Ctrl+Alt+Q`.

### Diperbaiki
- Cek pembaruan otomatis sekarang berjalan 10 detik setelah start lalu berkala tiap 1 jam (sebelumnya 24 jam penuh), dengan retry bertahap saat jaringan belum siap, header `Cache-Control: no-cache`, serta tombol cek manual di Pengaturan.

## [0.1.10] - 2026-12-31

### Ditambahkan
- Foto profil asli akun Windows (D50) di topbar dan footer launcher, dibaca dari registry `AccountPicture\Users\<SID>` atau `ProgramData\Microsoft\User Account Pictures` dengan fallback ke inisial nama pengguna.
- Pin default launcher (D54) untuk aplikasi umum Windows 10 (disembunyikan otomatis bila tidak terpasang), tombol pin/unpin ke `pins.toml`, tombol ganti tampilan `Pinned` / `All Apps`, serta reset otomatis ke tampilan pin setiap kali launcher dibuka ulang.
- Menu klik kanan native di launcher (`Buka`, `Jalankan sebagai administrator`, `Buka lokasi file`, `Sematkan/Lepas sematan dari launcher`).
- Flyout popup ringan di topbar (D51) untuk Wi-Fi, suara, notifikasi, dan pengaturan cepat.

### Diperbaiki
- Menu flyout topbar (Wi-Fi, suara, notifikasi, pengaturan cepat, dan profil) kini muncul tepat di bawah topbar (`show_popup_menu_below`) dan tidak lagi memanjang ke atas.
- Label status non-klik di flyout Wi-Fi dan suara kini tampil sebagai teks info (`MF_GRAYED`), bukan garis pemisah kosong.
- Menjalankan Mashell baru (dari `cargo run`, `--release`, atau shortcut) kini otomatis meminta instance Mashell lama keluar lebih dulu lewat `Local\MashellQuit` agar appbar dilepas dan tidak terjadi appbar ganda.

## [0.1.9] - 2026-12-30

### Ditambahkan
- Menu profil di topbar (D53): klik nama akun menampilkan menu *Pengaturan Mashell, Kunci, Keluar akun, Tidur, Restart, Matikan, Mulai ulang Mashell, Keluar Mashell, Tentang Mashell*.
- Jendela GUI Pengaturan Mashell (*lazy* + hide, D52) yang menampilkan status `topbar_hide_fullscreen`, `check_updates`, mode dock, versi aplikasi, dan tombol buka `config.toml`.
- Pembacaan level volume master dan status mute Windows via COM (`IAudioEndpointVolume`) untuk ikon volume dinamis di topbar.
- Fallback nama PC (`COMPUTERNAME`) / `"Pengguna"` pada `user_name()` bila `GetUserNameW` kosong (D50).

### Diperbaiki
- Desktop (`Progman`, `WorkerW`) dan taskbar (`Shell_TrayWnd`) diabaikan dari pengecekan layar penuh agar topbar dan dock tidak ikut tertutup saat berada di desktop.
- Ambang sinyal `wifi_signal_bars()` disesuaikan (`0..=40 / 41..=74 / >=75`) agar lebih akurat mendekati indikator Wi-Fi Windows 10.

## [0.1.8] - 2026-12-30

### Diperbaiki
- Topbar kini disembunyikan saat aplikasi layar penuh di latar depan (polling ringan 300 ms) dan dipulihkan gaya tool window-nya saat kembali tampil.
- Topbar dipaksa tetap menempel di tepi paling atas (`y = 0`) setelah Mashell dimatikan paksa (mis. lewat Task Manager) dan dibuka ulang.
- Area pemicu auto-hide/intellihide dock dibatasi hanya di rentang horizontal pil dock (bukan seluruh tepi bawah), area aktif diperluas mencakup tinggi pil saat tampil, dan ditambah jeda hysteresis 600 ms sebelum sembunyi.
- Ikon Wi-Fi di topbar kini membaca kekuatan sinyal aktual lewat `WlanQueryInterface` (0–3 bar, lengkung tidak aktif diredupkan).

## [0.1.7] - 2026-12-30

### Ditambahkan
- Mode `--debug-windows` kini ikut mencetak AUMID (`PKEY_AppUserModel_ID`) setiap jendela untuk spike pemisahan PWA (Q18).
- Pemisahan slot dock untuk PWA berbasis Chromium berdasarkan kombinasi `exe` + `AppUserModelID` secara dinamis (`._crx_`), dengan nama/huruf awal sementara dari judul jendela (Q18).
- Menu klik kanan native Win32 di dock (`Buka jendela baru`, `Pin ke dock` / `Unpin dari dock`, `Tutup jendela`, `Buka Recycle Bin`, `Kosongkan Recycle Bin`) dengan penyimpanan pin di `%APPDATA%\Mashell\pins.toml` (Tahap 3c, D45 / Q17).
- Smart auto-hide (intellihide) sebagai mode bawaan dock (`dock_mode` di `config.toml`: `intellihide`, `always`, `auto_hide`) dan opsi `topbar_hide_fullscreen` (Tahap 3d, D47 / Q19).
- Pemantauan Recycle Bin realtime lewat `SHChangeNotifyRegister` pada jendela pesan tersembunyi + polling cadangan 60 detik (Tahap 3e, D48 / Q20).
- Pemisahan pelacakan jendela Recycle Bin dari File Explorer di dock sehingga indikator aktif/penghitung menyala di ikon Recycle Bin sendiri (Q20 / D48).

### Diperbaiki
- Pembukaan dan pin PWA memakai shortcut `.lnk` dari `apps.cache` serta fallback ikon dari `apps.cache`.
- Gerbang `ci-ok` di `ci.yml` menganggap status `cancelled` akibat pembatalan otomatis push baru aman (D46).

## [0.1.6] - 2026-12-29

### Diperbaiki
- Klik ikon Recycle Bin di dock saat jendelanya sedang di depan kini meminimalkannya.
- Pin bawaan tidak lagi menyertakan `notepad.exe` (hanya File Explorer dan Command Prompt).
- Shortcut di installer menambahkan `WorkingDir: "{app}"` dan kegagalan `SetWindowPos` pada appbar dicatat ke log.

## [0.1.5] - 2026-12-29

### Diperbaiki
- Pin bawaan yang programnya tidak ada di PC (mis. `notepad.exe`) tidak ditampilkan lagi; pin dari `config.toml` tetap tampil.
- Kegagalan membuka aplikasi mencatat kode `ShellExecuteW` di log.

### Diubah
- Klik pada aplikasi berjendela satu yang sedang di depan meminimalkannya. Aplikasi berjendela banyak tetap berganti melingkar.

## [0.1.4] - 2026-12-29

### Diperbaiki
- Uninstall atau pasang ulang tidak lagi meninggalkan ruang kosong di atas layar: installer meminta Mashell keluar dengan rapi (appbar dilepas) sebelum mematikan paksa (D43).

### Diubah
- Pembaruan tidak lagi diunduh atau dipasang otomatis: klik pil untuk mengunduh, klik lagi untuk memasang. Versi terpasang memakai Setup senyap, versi portable menukar exe (D41).
- Sisa pembaruan (`.old`, `.new`, folder `update`) dibersihkan setelah versi baru berjalan.

### Ditambahkan
- Argumen `--quit`.
- Installer `Mashell-Setup.exe` (Inno Setup, per-pengguna tanpa admin) dengan uninstaller dan opsi autostart; versi portable tetap ada (D40, D42).

### CI
- Laporan kegagalan CI kini ditulis otomatis sebagai satu komentar tetap di PR (job `lapor-pr`, `scripts/ci/komentar.py`), diperbarui tiap push
  dan berubah jadi "CI hijau" setelah lulus, supaya log tidak perlu disalin manual (D38). Log yang memutus pagar kode dinetralkan.

### Dokumen
- `docs/riset/`: bahan riset per fitur dengan daftar periksa (belum lengkap, lihat indeksnya).

## [0.1.3] - 2026-12-27

### Ditambah
- Tahap 3 (dock), potongan 4: klik ikon dock. Pin yang belum berjalan dibuka (ShellExecute), aplikasi yang berjalan diaktifkan lewat
  `windows_watch::activate`, dan klik berulang pada aplikasi dengan banyak jendela berganti melingkar menurut urutan HWND (tetap, tidak ikut
  z-order). Slot di `src/dock_model.rs` kini membawa daftar HWND, aksi klik ada di `click_action` (murni, dites di Linux).
- Recycle Bin di ujung kanan dock: tong digambar sendiri di `ui/dock.slint` (terang bila ada isinya), isinya ditanyakan lewat
  `SHQueryRecycleBinW` setiap 10 detik, klik membuka folder (`shell:RecycleBinFolder`). Efek samping: sel dock menyala tipis saat disorot.
- Rilis ini sekaligus bukti pembaruan otomatis: 0.1.2 yang sedang berjalan harus menawarkan 0.1.3.

## [0.1.2] - 2026-12-27

### Ditambah
- Pembaruan otomatis (D35, menggantikan D28): `src/update.rs` memeriksa rilis terbaru di GitHub (~15 detik setelah start, lalu sehari sekali),
  mengunduh `mashell.exe` dan `mashell.exe.sha256` lewat `curl.exe` bawaan Windows (HTTPS saja), mencocokkan SHA-256, lalu menukar exe
  saat start berikutnya atau lewat pil "Update X: mulai ulang" di bar. Exe lama jadi `mashell.exe.old` dan dikembalikan bila penukaran gagal.
  `check_updates = false` di atas `config.toml` mematikannya (bawaan aktif). SHA-256 sendiri diimplementasikan (dites dengan vektor baku),
  tanpa dependensi baru. Pembaruan pertama baru bisa dibuktikan saat rilis setelah 0.1.2 terbit.
- Tahap 3 (dock), potongan 3: `ui/dock.slint` dan `src/dock.rs`, pil dock di bawah tengah layar (tanpa taskbar, Alt+Tab, dan rebutan fokus).
  Ikon pin dari `config.toml` dibuat proses anak `--build-cache` ke `%LOCALAPPDATA%\Mashell\pins.cache` (proses utama hanya membaca,
  pin tanpa ikon tampil dengan huruf awal). Jendela dikelompokkan per exe dengan penghitung (tampil bila 2 jendela atau lebih),
  urutan ikon tetap (pin sesuai config, lalu aplikasi lain menurut kemunculan pertama), titik di bawah ikon menandai aplikasi
  berjalan dan ungu bila sedang di latar depan. Peristiwa jendela digabung dengan debounce 120 ms (`slint::Timer`). Logika susunan
  ada di `src/dock_model.rs` (murni, dites di Linux). Belum ada klik (potongan 4), Recycle Bin, dan musik. Tanpa dependensi baru.
- Tahap 3 (dock), potongan 2: `src/win/windows_watch.rs` (daftar jendela aplikasi lewat `EnumWindows`, pemberitahuan
  perubahan lewat `SetWinEventHook`, `activate`) dan `src/win/window_filter.rs` (penyaring jendela aplikasi dan pencocokan
  pin, dites di Linux). Mode uji `mashell --debug-windows` mencatat daftar jendela dan perubahannya selama 30 detik ke log.
  Menambah fitur crate `windows`: `Win32_UI_Accessibility` dan `Win32_Graphics_Dwm` (tanpa dependensi baru).
- `scripts/apply-zip.ps1`: menerapkan zip hasil kerja agent ke repo (ekstrak ke folder sementara, salin, proses `_hapus.txt`, hapus zip).
- Tahap 3 (dock), potongan 1: `src/config.rs` membaca daftar pin dari `%APPDATA%\Mashell\config.toml`
  (tabel `[[pin]]` dengan `name` dan `target`). Tanpa file atau tanpa pin valid, dipakai pin bawaan
  (File Explorer, Command Prompt, Notepad). Parser ditulis sendiri, tanpa dependensi baru. Belum terhubung ke UI.
- `docs/PANDUAN-ANDRA.md`: catatan untuk pemilik (alur harian, teks Project instructions, menyambung GitHub, pindah akun).
- `docs/LOG.md`: arsip log sesi dan daftar uji tahap lama.

### Diperbaiki
- Bar dan launcher masih muncul di Alt+Tab: winit memberi `WS_EX_APPWINDOW` yang mengalahkan `WS_EX_TOOLWINDOW`. Gaya itu kini
  dibuang, dan untuk launcher diterapkan ulang setiap kali ditampilkan (winit menulis ulang gaya saat tampil).
- Bar: ikon wifi digambar dengan `Path` sehingga tepat di tengah (glyph Segoe MDL2 Assets tidak simetris). Ikon lain tetap glyph (D25).

### Berubah
- Penyegaran cache lewat proses anak kini diatur di `main.rs`: satu proses anak untuk `apps.cache` dan `pins.cache`, dijalankan
  bila cache aplikasi tua (6 jam) atau daftar pin di config berbeda dari `pins.cache`. Launcher dan dock membaca ulang setelah selesai.
- Rilis berisi `mashell.exe` dan `mashell.exe.sha256` saja, tanpa zip (D33). `scripts/ci/package.py` menyalin exe dan menulis SHA-256-nya,
  `scripts/ci/verify.py` memeriksa tiap `.exe` terhadap `.sha256` pasangannya, dan `ci.yml` serta `release.yml` menyesuaikan.
  Catatan rilis menautkan LICENSE dan README, kode sumber tetap lewat arsip otomatis GitHub. Teks pasang di README diperbarui
  (termasuk cara mencocokkan SHA-256 di PowerShell). Rilis yang sudah terbit (0.1.1 dan sebelumnya) tetap zip. Format baru
  baru terpakai pada rilis berikutnya, yaitu saat versi di `Cargo.toml` naik.
- Alur serah hasil (D31, D32): perubahan hanya dokumen langsung ke `main`; judul dan deskripsi PR berupa blok teks di chat sesuai template
  PR (tanpa `Set-Clipboard`); pesan commit singkat dengan badan 2 sampai 4 baris. Keputusan dock (D34) dicatat.
- Dokumen diselaraskan: ROADMAP Tahap 3, ARCHITECTURE (struktur dan format cache), DECISIONS (D9, D18, Q4, Q8, Q15, Q16), PANDUAN-ANDRA (cara membaca log).
- Alur kerja git: satu topik satu branch satu PR, squash merge setelah `CI OK` hijau (D30). Agent memberi blok PowerShell (here-string
  untuk pesan commit dan PR) dan "Prompt sesi berikutnya" yang spesifik di akhir tiap sesi, tersimpan di PROGRESS.md.
- Aturan "satu jalur kerja" agar pekerjaan tidak dobel (clone sandbox sebagai tempat kerja, sinkronisasi Project hanya cadangan).
- Permintaan Q9 sampai Q12 disetujui menjadi D26 sampai D29 (taskbar, autostart, cek pembaruan, logo). Q13 dan Q14 terbuka.
- Sebutan nama model di dokumen dan teks CI diganti "agent". Blok ringkasan CI kini bernama "Salin ke agent".
- `AGENTS.md`: tambah cara menyerahkan hasil (zip file yang berubah + pesan commit, agent tidak push), definisi
  "selesai", batasan sandbox, dan gaya commit yang mengikuti Conventional Commits (tanpa trailer atribusi).
- ROADMAP Tahap 5 dan DECISIONS Q9 sampai Q12: permintaan hapus tombol ×, autostart, sembunyikan taskbar Windows,
  cek pembaruan, dan logo/ikon aplikasi dicatat, rancangan menunggu persetujuan.
- `docs/PROGRESS.md` dipangkas jadi status, langkah berikutnya, dan tabel pengukuran. Sisanya pindah ke `docs/LOG.md`.

### Dihapus
- `docs/HANDOFF.md` (belum terhapus di repo sebelumnya, kini dihapus), isinya digabung ke `docs/PANDUAN-ANDRA.md`.

## [0.1.1] - 2026-12-24

Perbaikan keamanan skrip CI, perapihan alur CI dan rilis, dan penyederhanaan panduan serah terima.

### Berubah
- **CI dipecah** menjadi job `changes`, `meta`, `fmt`, `lint`, `build`, dan satu gerbang `CI OK`. Bila
  perubahan hanya dokumen atau pengaturan, format, lint, dan build dilewati. PR hanya perlu menunggu `CI OK`.
- **Rilis memakai artefak dari run CI yang lulus**, tidak build ulang. Rilis terbit otomatis bila versi di
  `Cargo.toml` naik dan tag belum ada, sebagai rilis stabil (Latest). Hanya versi dengan akhiran
  (misalnya `0.2.0-rc.1`) yang ditandai pra-rilis. Zip dicek SHA-256-nya sebelum diterbitkan.
- Semua GitHub Action dipin ke SHA commit penuh (Dependabot tetap memperbaruinya).
- Cache dependensi hanya ditulis oleh `main`, PR hanya membaca.
- Panduan serah terima antar akun disederhanakan: cukup `AGENTS.md`, `docs/PROGRESS.md`, dan satu pesan awal.

### Diperbaiki
- Temuan SonarCloud pada skrip CI: argumen versi, path berkas, dan program yang dijalankan kini divalidasi
  (path harus di dalam folder kerja, versi harus berbentuk semver). Pembungkus langkah CI kini berupa
  `scripts/ci/step.sh` (bukan Python), dan daftar berkas yang berubah dibaca dari stdin, jadi tidak ada lagi
  skrip Python yang menjalankan perintah dari argumen.
- Workflow Release tidak lagi melakukan checkout commit dari event pemicu (temuan "untrusted code from a fork").
  Ia membaca versi dari `main` dan mencari run CI `main` yang lulus dan punya artefak versi itu.
- Langkah "Versi punya catatan di CHANGELOG" di CI memanggil skrip yang salah sehingga job `Versi dan skrip`
  selalu gagal.
- `report.py` tidak lagi memakai hasil `main()` yang tidak mengembalikan apa pun.
- README: tautan lencana platform dan Rust kini menuju halaman yang benar.

### Dihapus
- `scripts/handoff.ps1` dan aturan `.gitignore` untuk `handoff-pack.md`.

## [0.1.0] - 2026-12-24

Rilis pertama yang bisa dipakai: bar atas dan launcher berjalan. Diuji di Windows 10 Enterprise LTSC
21H2 (build 19044) pada Asus AIO V222UA dengan RAM 8 GB.

### Ditambahkan
- **Bar atas** sebagai appbar di tepi atas layar (`SHAppBarMessage`): jendela lain tidak menutupinya dan
  ruang layar dikembalikan saat keluar maupun saat panic.
- Isi bar: tombol keluar (×), "Apps Menu", CPU%, tanggal dan jam, RAM terpakai/total, ikon pintasan
  (wifi, volume, notifikasi, pengaturan), dan nama user. Pembaruan lewat satu timer 1 detik.
- Bar tidak muncul di taskbar dan tidak merebut fokus saat diklik.
- **Launcher**: panel di tengah layar berisi grid 7 kolom aplikasi dari shortcut Start Menu. Dibuka lewat
  tombol "Apps Menu" atau Alt+Space, ditutup dengan Esc atau saat kehilangan fokus.
- Pencarian ketik langsung, navigasi panah dan Enter, kolom pencarian dengan placeholder.
- Menu power: Kunci, Tidur, Restart, Matikan (Restart dan Matikan butuh klik dua kali).
- Cache daftar aplikasi dan ikon di `%LOCALAPPDATA%\Mashell\apps.cache`. Pemindaian dijalankan proses
  anak (`mashell --build-cache`) agar RAM proses utama tetap kecil. Cache dianggap basi setelah 6 jam.
- Pengambilan ikon dengan jalur cadangan lewat daftar gambar sistem (`SHGetImageList`).
- Hotkey keluar darurat Ctrl+Alt+Q.
- Log ke `%LOCALAPPDATA%\Mashell\mashell.log` (dipotong bila lebih dari 256 KB), baris pertama mencatat versi.
- Infrastruktur proyek: GitHub Actions untuk CI (rustfmt, clippy, build rilis) dan rilis otomatis saat versi
  naik, Dependabot, template issue dan pull request, `CODEOWNERS`, `SECURITY.md`, `CONTRIBUTING.md`,
  `CODE_OF_CONDUCT.md`, lisensi GPL-3.0-only.
- Ringkasan CI dan rilis memuat blok "Salin ke agent" (konteks + potongan error) bila ada langkah gagal.
- Dokumen untuk melanjutkan pekerjaan antar sesi dan akun: `AGENTS.md`, `docs/HANDOFF.md`,
  `docs/PROGRESS.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/UI-SPEC.md`,
  `docs/GITHUB-SETUP.md`.
- Skrip pengukuran RAM `scripts/measure.ps1`.

### Berubah
- Renderer Slint dipilih `software`: 3,8 MB private lawan 31,8 MB untuk femtovg pada jendela uji.
- Semua warna launcher ditulis eksplisit dan skema warna dipaksa gelap, supaya tidak ikut Light Mode Windows.
- Profil rilis kecil: `opt-level = "s"`, LTO, `codegen-units = 1`, strip, `panic = "abort"`.

### Diperbaiki
- Tombol "Apps Menu" tidak bereaksi karena area kliknya hanya menutupi sebagian pil.
- Tanda × pada tombol keluar tidak berada di tengah lingkaran.
- Pemindaian ikon di proses utama menaikkan RAM dari 3,4 MB ke 40,1 MB. Dipindah ke proses anak.
- Ikon kosong untuk beberapa aplikasi (Access, Administrative Tools, Benchmark, Calculator, Component Services).
- Hasil kompilasi `.slint` lama yang terpakai setelah berkas diganti: `build.rs` kini memaksa kompilasi ulang
  bila isi folder `ui` berubah.

### Hasil ukur (build rilis)
| Keadaan | Private | Working Set |
|---|---|---|
| Hanya bar | 3,40 MB | 15,20 MB |
| Bar + launcher, launcher belum dibuka | 11,10 MB | 26,60 MB |
| Launcher terbuka | 11,20 MB | 30,70 MB |
| Setelah buka-tutup 10 kali | 11,30 MB | 31,00 MB |

Pembanding: Seelen UI memakai 753,2 MB (627,1 MB di antaranya WebView2) pada mesin yang sama.

### Diketahui, belum diselesaikan
- Klik kedua pada ikon wifi dan notifikasi tidak menutup panelnya. Panel dibuka lewat URI Windows
  dan penutupannya tidak bisa dikendalikan (lihat D19 di `docs/DECISIONS.md`).
- Ikon volume membuka jendela Pengaturan Suara, bukan slider mini.
- Belum ada penanganan aplikasi layar penuh dan perubahan resolusi, dan baru mendukung satu monitor.
- Hanya aplikasi dari shortcut Start Menu (tanpa aplikasi UWP). Tombol "All Apps" belum berfungsi.

## [0.0.1] - 2026-12-24

Tahap perencanaan dan proyek uji. Belum dirilis sebagai biner.

### Ditambahkan
- Dokumen perencanaan, screenshot target tampilan, dan proyek uji Slint (jendela kecil transparan bersudut
  membulat) untuk mengukur renderer.

[Belum dirilis]: https://github.com/bimofakot/Mashell/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/bimofakot/Mashell/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/bimofakot/Mashell/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/bimofakot/Mashell/releases/tag/v0.1.0
