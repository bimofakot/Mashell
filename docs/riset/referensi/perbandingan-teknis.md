# Perbandingan Shell Lain — API, Jebakan & Sumber

## 4. API dan teknik Windows 10

- **Reservasi ruang (AppBar)**: `SHAppBarMessage` (`shell32.dll`) dengan `ABM_NEW/QUERYPOS/SETPOS/REMOVE` dipakai bar Mashell dan Command Palette Dock; callback `ABN_FULLSCREENAPP`, `ABN_POSCHANGED` ada di RISET-FITUR.md bagian 5 `[sumber: RISET-FITUR.md dan Microsoft Q&A di sana]`.
- **Thumbnail jendela**: `DwmRegisterThumbnail` (Windows Vista+, `dwmapi.dll`), tujuan harus milik proses kita, kedua jendela top-level, unregister dari proses yang sama `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail]`.
- **Taskbar extensions**: `ITaskbarList3` (Windows 7), jump list `ICustomDestinationList` (Windows 7), overlay icon satu per grup `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions]`. Mengonsumsi data dari aplikasi lain memerlukan hook; tidak ada API dokumentasi untuk shell pengganti `[analisis agent]`.
- **Cloaked**: `DWMWA_CLOAKED` (`DWM_CLOAKED_APP/SHELL/INHERITED`), tidak didukung Windows 7 dan sebelumnya `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute]`. `DWMWA_WINDOW_CORNER_PREFERENCE` khusus Windows 11 build 22000 (dilarang).
- **Aero Peek**: `DwmSetWindowAttribute` dengan `DWMWA_DISALLOW_PEEK`/`DWMWA_EXCLUDED_FROM_PEEK` dan fungsi peek tak terdokumentasi `[belum terverifikasi]`.
- **Hotkey**: `RegisterHotKey`; PowerToys memakai hook keyboard terpusat (opsional) agar bekerja di jendela elevated `[sumber: learn.microsoft.com/windows/powertoys/run]`.

## 5. Jebakan dari proyek lain

- ExplorerPatcher: pembaruan build Windows memecahkan taskbar Windows 10 yang ditiru; contoh: taskbar crash saat layar penuh pada build 26220.9343+ (#5191) dan crashloop pada 29634+ (#5128) `[sumber: https://github.com/valinet/ExplorerPatcher/blob/master/CHANGELOG.md]`. Pelajaran: jangan bergantung pada struktur internal Explorer.
- 7+ Taskbar Tweaker: tidak mendukung taskbar Windows 11 dan "mungkin tidak akan pernah" `[sumber: ramensoftware.com]`.
- TaskbarX: Store version tidak bisa menghapus tugas terjadwalnya sendiri, harus dihapus manual di Task Scheduler; dukungan Windows 11 terbatas hingga build 22621.1265 `[sumber: README]`. Pelajaran: autostart harus bisa dimatikan dari aplikasi sendiri (D27).
- Komorebi: lisensi bukan OSS biasa dan menampilkan splash untuk pengguna korporat/MDM `[sumber: README, LICENSE.md]`. Jangan memakai kode darinya.
- YASB: tidak ada lisensi eksplisit di README; periksa sebelum membaca kode lebih jauh `[sumber: README]`.
- Nexus Ultimate: banyak fitur berbayar; versi gratis dibatasi `[sumber: winstep.net]`.
- PowerToys Run: hotkey tidak bekerja di jendela elevated tanpa hook terpusat; kill UWP mengakhiri semua instance `[sumber]`.
- Pencarian isu khusus Seelen ada di `seelen-ui.md`.

## 6. Pertimbangan untuk Mashell

- **Standar minimum (P1)**: ikon pin + berjalan + penanda, klik berganti/minimize, klik kanan jump list/pin, layar penuh, restart Explorer, pemulihan taskbar, auto-hide opsional. Yang belum ada di kode: minimize-on-click (Tahap 3b), klik kanan (3c), auto-hide (3d), ketahanan (3e), pengaturan (Tahap 4).
- **Pembeda yang realistis tanpa menaikkan RAM**: RAM jauh di bawah Seelen, tanpa admin, jalan di Windows 10 LTSC, dock+bar+launcher dalam satu proses, tanpa suntikan DLL. Kelemahan umum produk pembanding yang bisa dimanfaatkan: kerapuhan terhadap pembaruan Windows (mod Explorer), konsumsi RAM webview (Seelen, Zebar), lisensi terbatas (Komorebi, Nexus Ultimate), dan butuh admin.
- **D26 dan hotkey Alt+Space (D18)**: sama dengan PowerToys Run dan Flow Launcher. Jika Andra memasang keduanya bentrok; pertimbangkan kunci hotkey bisa diubah di config.
- **D37**: pola opt-in Komorebi cocok sebagai pembenaran.
- **Q18**: id berstrata YASB (AUMID lalu path lalu hwnd) adalah rancangan yang sudah terbukti di proyek lain.
- **Q19**: pola Command Palette Dock (auto-hide menyerah bila tepi yang sama dipakai taskbar auto-hide) menyangkut D26 (taskbar disembunyikan): bila taskbar disembunyikan oleh Mashell, aturan itu tidak berlaku, tapi bila gagal menyembunyikan, dock harus tahu.
- **Q23 (launcher)**: PowerToys Run membersihkan kueri saat dibuka (opsi); kebiasaan Spotlight/Run: selalu mulai bersih. Tampilan awal "pin" lalu "All apps" mirip Start Windows 10 (ubin) dan Launchpad.
- **Anggaran RAM**: Command Palette Dock, Flow Launcher (.NET), YASB (Python+Qt), Zebar (webview) semuanya memakai runtime besar; tidak ada angka RAM yang saya klaim di dokumen ini (tidak ada sumber yang saya buka memuat angka).

## 7. Usul pertanyaan terbuka untuk Andra

- **Ikon "memerlukan perhatian"**: tampil sebagai warna latar/ikon berkedip, atau tidak diperlukan dulu?
- **Hotkey launcher**: tetap Alt+Space (bentrok dengan PowerToys Run/Flow Launcher bila terpasang) atau bisa diubah di config?
- **Pratinjau hover**: pilihan thumbnail DWM atau hanya tooltip judul.
- **Gabung ikon**: selalu per exe (D34), atau opsi "jangan gabung" seperti taskbar Windows 10?
- **Peek (pudarkan desktop)** saat hover pratinjau: perlu atau dilewatkan?
- **Mode aman** (`--safe` atau tahan Ctrl saat start): perlu?

## 8. Sumber (diakses 27 Des 2026)

- Kode/repo: pencarian REST GitHub (stars/pushed_at/license) untuk rainmeter/rainmeter, amnweb/yasb, glzr-io/zebar, LGUG2Z/komorebi, glzr-io/glazewm, ramensoftware/windhawk, valinet/ExplorerPatcher, Flow-Launcher/Flow.Launcher, microsoft/PowerToys; clone dangkal ke /tmp: https://github.com/amnweb/yasb (docs/Configuration.md, Widgets.md, services/(Service)-Taskbar.md, Troubleshooting.md, Getting-Started.md), https://github.com/glzr-io/zebar (README, packages/client-api), https://github.com/glzr-io/glazewm (README), https://github.com/LGUG2Z/komorebi (README, LICENSE.md, komorebi-bar), https://github.com/ramensoftware/windhawk (README), https://github.com/valinet/ExplorerPatcher (README, CHANGELOG.md)
- Resmi: https://rainmeter.net/release-4-5-0 ; https://winstep.net/nexus.asp ; https://learn.microsoft.com/en-us/windows/powertoys/run ; https://learn.microsoft.com/en-us/windows/powertoys/command-palette/overview ; https://learn.microsoft.com/en-us/windows/powertoys/command-palette/dock ; https://support.apple.com/guide/mac-help/mchlp1119 ; https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions ; https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail ; https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute
- Komunitas/pers: https://github.com/creeper-0910/ExplorerPatcher-jp/wiki/All-features ; https://cdn.jsdelivr.net/gh/chrisand1998/taskbarx@master/README.md ; https://ramensoftware.com/7-taskbar-tweaker/comment-page-6 ; https://windowsreport.com/startallback-review/ ; https://raw.githubusercontent.com/Flow-Launcher/Flow.Launcher/dev/README.md ; https://github.com/Open-Shell/Open-Shell-Menu/wiki/FAQ ; https://www.morningstar.com/news/pr-newswire/20261209de15962/stardock-releases-start11-v3
- Tidak terbuka (ditandai `[belum terverifikasi]`): halaman RocketDock/ObjectDock (Wikipedia, Neowin diblokir/tak terbaca), taskbar dan Start Windows 10 (halaman Microsoft Support), Launchpad dan Spotlight (Apple).
