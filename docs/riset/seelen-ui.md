# Seelen UI (fitur, pengaturan bawaan, jebakan) — Riset Mashell

Dibuat 27 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D2, D5, D9/D26, D34, D36, D37, Q15, Q19, Q21, Q22, Q23, Tahap 3b–5

Penanda klaim: `[sumber]` ada tautan, `[analisis agent]` kesimpulan agent, `[perlu uji]` harus dibuktikan di Windows, `[belum terverifikasi]` tidak ada sumber primer. "Kode Seelen" = hasil membaca clone dangkal https://github.com/eythaann/Seelen-UI (commit 23 Des 2026) di /tmp, hanya untuk mencatat PERILAKU dan NILAI BAWAAN. Seelen berlisensi GPL, tidak ada kode atau aset yang disalin.

## 1. Ringkasan

Seelen UI per 27 Des 2026 ada di **v2.9.0** (dirilis 23 Des 2026), basis Rust + Tauri + WebView2 dengan UI Svelte/React `[sumber: https://seelen.io/apps/seelen-ui/releases/ , README repo]`. Ia bukan hanya dock + bar: ada tiling window manager, wallpaper manager, task switcher, workspace, flyout, tray, menu daya, dan sistem widget/tema/plugin. Bagian yang relevan untuk Mashell adalah SeelenWeg (dock), Fancy Toolbar (bar atas), Apps Menu (launcher), dan jendela Pengaturan. Dokumen ini mencatat peta fitur, nilai bawaan yang diambil langsung dari berkas pengaturan di repo, perilaku detail kecil (auto-hide, preview, siklus jendela, badge, jump list), serta isu nyata yang menjadi jebakan. Temuan penting: Seelen butuh layanan berhak admin dan DLL yang disuntik ke `explorer.exe` untuk menyembunyikan taskbar dan membaca badge. Itu bertabrakan dengan aturan Mashell "tanpa admin" dan harus dicari jalan lain.

## 2. Peta perilaku standar (Seelen UI)

### 2.1 Riwayat rilis penting `[sumber: changelog.md di repo; tanggal dari https://seelen.io/apps/seelen-ui/releases/]`

| Versi | Tanggal | Yang penting untuk Mashell |
|---|---|---|
| v1.0.0 | 10 Apr 2024 | Rilis stabil pertama (beta pertama 22 Feb 2024) |
| v2.0.0 | 11 Okt 2024 | Mulai seri 2.x |
| v2.1.0 | 2 Feb 2025 | Menu klik kanan item dock "buka jendela baru", modul pengguna, pintasan Win+angka untuk item dock |
| v2.2.0 | 23 Mar 2025 | Opsi mematikan pembuatan thumbnail aplikasi (dock), kunci item dock/toolbar, penghitung instance, posisi toolbar, ikon menu mulai kustom, tombol hibernate |
| v2.3.0 | 30 Apr 2025 | Plugin toolbar (JS), data jarak jauh, popup yang bisa dipakai ulang |
| v2.3.3 | 2025 (tanggal pasti belum diverifikasi) | Label jendela terbuka di dock (opsional) |
| v2.4.0 | 17 Agu 2025 | Wallpaper, workspace per monitor dan persisten, pintasan paksa restart GUI Ctrl+Win+Alt+R |
| v2.4.2 | 2025 | Mode performa (Seelen sendiri) |
| v2.4.4 | 2025 | Pintasan darurat menghentikan proses Seelen: Ctrl+Win+Alt+K |
| v2.4.5 | 2025 | Widget system tray, menu daya |
| v2.4.6 | 2025 | Klik tengah pada pratinjau item dock menutup jendela |
| v2.5.0 | 11 Feb 2026 | Modul toggle desktop di dock, aksi sudut di toolbar, menu mulai baru, flyout (volume/brightness/workspace/notifikasi), plugin pemakaian sumber daya |
| v2.5.5 | 2026 | Mode performa ekstrem mematikan semua animasi CSS; ikon profil browser kustom menggantikan ikon exe; "pin to dock" di Apps Menu |
| v2.5.7 | 2026 | Pisahkan jendela jadi item terpisah di dock, modul tempat sampah, interval polling sumber daya bisa diubah |
| v2.5.9 | 2026 | Aksi klik tengah di item dock bisa diatur, tombol reset konfigurasi per widget |
| v2.6.0 | 28 Apr 2026 | Dukungan Game Mode (webview ditutup saat game mode), flag optimasi tak stabil |
| v2.7.0 | 8 Jun 2026 | Icon Editor, auto-hide dimatikan di layar sentuh, ikon aplikasi di menu klik kanan dock, banyak perbaikan hitbox/layar penuh |
| v2.7.2 | 2026 | Wallpaper HTML, perbaikan dock/toolbar tidak di atas setelah keluar layar penuh |
| v2.8.0 | 20 Jul 2026 | Sistem plugin untuk dock, jam/jaringan/bluetooth/notifikasi/tray/keyboard/baterai/volume sebagai plugin dock, separator |
| v2.8.1 | 2026 | Ukuran item dock beragam, renderer canvas untuk plugin toolbar |
| v2.8.7 | 2026 | Ikon tray bisa di-pin, dukungan badge notifikasi aplikasi |
| v2.8.9 | 12 Okt 2026 | Pencarian Apps Menu mencakup halaman Pengaturan Windows dan Control Panel |
| v2.8.11 | 16 Nov 2026 | Pratinjau jendela LIVE di dock (statis bila mode performa), hover memunculkan pratinjau tanpa mencuri fokus, CLI `slu quit/restart` |
| v2.8.12 | 1 Des 2026 | Visibilitas item "On Workspace", status pin tray disimpan Seelen sendiri, snapshot WM bertahan |
| v2.8.13 | 14 Des 2026 | Ctrl+klik pada item berjendela banyak = siklus jendela, opsi "tampilkan saat start menu/desktop fokus", item dock untuk prompt UAC |
| v2.9.0 | 23 Des 2026 | Event musiman (tema Natal otomatis), wallpaper bawaan baru |

Catatan: pengembang membuat banyak rilis PATCH; fitur dock/toolbar matang bertahap selama 2 tahun. Itu pelajaran sendiri: daftar fitur di bagian 2 tidak perlu selesai sekaligus `[analisis agent]`.

### 2.2 Arsitektur proses (alasan RAM 753 MB dan kebutuhan admin) `[sumber: kode Seelen, src/hook_dll, src/service, src/background/platform/startup]`

- Satu proses utama Tauri membuat satu WebView2 per widget instance (toolbar, dock, popup) lalu banyak popup lazy. Isu pengguna soal ini: `#2044` (kurangi overhead dengan berbagi instance WebView, tutup), `#1827` (permintaan `--process-per-site`, 1,29 GB turun ke 512 MB menurut pelapor, tutup), `#1081` ("Extremly high RAM usage", tutup) `[sumber: pencarian isu github.com/eythaann/Seelen-UI, hanya judul terbaca]`. Pengaturan Seelen `unstableOptimizations` (bawaan mati) dan `suspendOnGameMode` (bawaan mati) ada karena ini.
- Ada **layanan terpisah** (`service`) yang mendaftar sebagai tugas terjadwal `\Seelen\Seelen UI Service`, dan menurut komentar kode, mendaftar/membatalkan entri autostart itu butuh elevasi. Aplikasi hanya membaca dan meluncurkannya `[sumber: kode Seelen, platform/startup]`.
- Untuk menyembunyikan taskbar asli, Seelen menyuntikkan `sluhk.dll` ke `explorer.exe` (subclass `Shell_TrayWnd` dan `Shell_SecondaryTrayWnd`), supaya taskbar tidak pernah tampil bahkan saat hover atau window alert. DLL otomatis melepas diri bila proses Seelen mati agar taskbar tidak macet tersembunyi `[sumber: kode Seelen, hook_dll/taskbar_guard.rs]`. Taskbar tetap dalam mode auto-hide supaya ruang kerja bebas.
- Badge (overlay icon) aplikasi diterima lewat hook di service (`ITaskbarList3::SetOverlayIcon` dari proses lain) dan lewat basis data WPN (`wpndatabase.db`) untuk badge notifikasi `[sumber: kode Seelen, windows_api/window_badges.rs dan wpn_service.rs]`.
- **[analisis agent]** Jalur "suntik DLL ke explorer + layanan admin" TIDAK boleh ditiru Mashell (AGENTS.md aturan 3 dan 10). Tujuan yang sama (taskbar tak muncul, badge) harus dicari cara tanpa admin atau dicoret.

### 2.3 Dock (SeelenWeg)

Nilai bawaan dibaca dari struct pengaturan `SeelenWegSettings` dan `Default` di `libs/core/src/state/settings/mod.rs` `[sumber]`.

**Item dan pin**
- Jenis item: `AppOrFile` (aplikasi/berkas/folder, dengan `pinned`, `umid`, `path`, `relaunch`, `preventPinning`), `Separator`, `Media` (kartu musik), `Plugin` (mis. menu mulai, tampilkan desktop, tempat sampah, tombol daya) `[sumber: libs/core/src/state/weg_items.rs]`.
- Tiga zona: `left`, `center`, `right`. Susunan awal di instalasi baru: kiri = tombol menu mulai + tampilkan desktop, tengah = hasil impor pin taskbar Windows (atau File Explorer bila kosong), kanan = tempat sampah `[sumber: kode, state/application/weg_items.rs]`. Impor pin taskbar Windows dilakukan sekali saat jalan pertama.
- Dock bisa diatur `isReorderDisabled` (kunci item) `[sumber]`.
- Item bisa ditambah file/folder lewat menu klik kanan dock ("tambah berkas"), serta separator `[sumber: kode, dockMenu.ts]`.
- Path MSIX/UWP di-resolve ulang saat dimuat (`resolve_msix_paths`) karena folder paket berubah tiap versi `[sumber: kode]`.

**Pengelompokan dan jendela**
- Jendela satu aplikasi dikelompokkan jadi satu item dengan penghitung (`showInstanceCounter`, bawaan **true**). Opsi `splitWindows` (bawaan false) memecah jadi item per jendela (v2.5.7) `[sumber]`.
- Visibilitas item non-pin (`temporalItemsVisibility`): `All` (bawaan), `OnMonitor`, `OnWorkspace`. Visibilitas pin: `Always` (bawaan) atau `WhenPrimary` `[sumber]`.
- Label judul jendela (`showWindowTitle`, bawaan **false**) `[sumber]`.
- Klik pada item berjendela banyak: bila widget pratinjau aktif, klik memunculkan pratinjau; Ctrl+klik selalu berganti jendela (meniru taskbar asli); bila pratinjau mati klik biasa berganti jendela. Pemilihan jendela berikutnya: pakai jendela yang terakhir diklik cepat, lalu jendela aktif, lalu urutan dock melingkar; bila tak satu pun aktif, pilih jendela dengan fokus terakhir paling baru `[sumber: kode, ui/svelte/weg/windowCycle.ts; changelog v2.8.13, isu #1757]`.
- Klik tengah (`middleClickAction`): `CloseApp` atau `OpenNewInstance` (bawaan di kode: **OpenNewInstance**) `[sumber]`.
- Pintasan Win+1..9 dan Win+0 meluncurkan atau memfokuskan item dock ke-1..10 (`foreground-or-run-app`), ditandai readonly `[sumber: widgets/weg/metadata.yml]`.
- Penanda "memerlukan perhatian" (flashing): `revealOnAttention` = `Never` / `WhileFlashing` / `UntilActivated` (bawaan **UntilActivated**, meniru taskbar asli) `[sumber]`.
- Prompt UAC dari latar belakang ditampilkan sebagai item dock yang membuka prompt, karena tersembunyi di balik taskbar asli yang disembunyikan (v2.8.13, isu #1980) `[sumber: changelog]`.

**Menu klik kanan item** `[sumber: kode, appMenu.ts, dockMenu.ts, generalMenu.ts]`
- Jump list aplikasi (kategori, entri, tugas) dengan pin/unpin entri, hapus entri; pembacaan jump list lewat berkas jump list di disk dan interface Windows 7/10 `IAutomaticDestinationList` (ada varian `Win10`).
- Pin/Unpin, nama aplikasi (buka jendela baru), "Jalankan sebagai", "Buka lokasi berkas", "Edit ikon aplikasi", "Tutup jendela" (jamak bila banyak), "Paksa tutup" (`showEndTask`, hanya bila mode pengembang aktif, bawaan false).
- Klik kanan area kosong dock: modul (daftar plugin dock + media), tambah berkas, tambah separator, kunci/buka kunci item, Task Manager, Pengaturan.
- Klik kanan tempat sampah: "Kosongkan tempat sampah".

**Pratinjau dan thumbnail**
- Pratinjau di jendela terpisah (widget `@seelen/weg-preview`, popup lazy): daftar jendela dengan judul dan gambar. Sampai v2.8.10 berupa tangkapan statis (WebP kualitas 75, dikecilkan bila sisi > 1024 px, hash isi untuk menghindari kirim ulang, sampel warna tepi 7 titik per sisi untuk warna latar). Sejak v2.8.11 berupa **thumbnail live DWM** (`DwmRegisterThumbnail`), hanya layout dan opasitas yang dikirim ke webview, DWM yang menggambar. Bila mode performa aktif, kembali ke snapshot statis `[sumber: kode, app_previews/domain.rs dan live_previews.rs; changelog v2.8.11]`.
- Tangkapan statis diperbarui saat judul atau persegi panjang jendela berubah dan saat jendela dipulihkan (ada jeda sedikit sampai isi digambar) `[sumber: kode, app_previews/application/windows.rs]`.
- Opsi mematikan pembuatan thumbnail (v2.2.0), klik tengah pada pratinjau menutup jendela (v2.4.6), hover memunculkan pratinjau tanpa mencuri fokus (v2.8.11).
- Pratinjau musik: kartu kontrol media di pratinjau (komponen `MediaControls`).

**Layout, ukuran, posisi (nilai bawaan `[sumber: Default di mod.rs]`)**

| Kunci | Bawaan | Catatan |
|---|---|---|
| `enabled` | true | |
| `mode` | `MinContent` | alternatif `FullWidth` |
| `position` | `Bottom` | `Left/Right/Top/Bottom` |
| `size` (ukuran ikon) | 40 px | |
| `margin` | 8 px | |
| `padding` | 8 px | |
| `spaceBetweenItems` | 8 px | |
| `hideMode` | `OnOverlap` | `Never/Always/OnOverlap` |
| `delayToShow` | 100 ms | |
| `delayToHide` | 800 ms | |
| `showOnShellFocus` | true | tampil saat start menu/desktop fokus pada OnOverlap |
| `revealOnAttention` | `UntilActivated` | |
| `showInstanceCounter` | true | |
| `showWindowTitle` | false | |
| `splitWindows` | false | |
| `temporalItemsVisibility` | `All` | |
| `pinnedItemsVisibility` | `Always` | |
| `middleClickAction` | `OpenNewInstance` | |
| `showEndTask` | false | |

Tinggi total dock = `size + 2*padding + 2*margin` (jadi 40+16+16 = 72 px pada bawaan) `[sumber: fungsi total_size]`.

**Animasi** `[sumber: kode, ui/svelte/weg/transitions.ts]`: item yang hilang keluar dengan transisi 240 ms (easing cubicOut) berupa skala dan fade serta penciutan lebar/tinggi dan margin; saat start awal (600 ms pertama) transisi masuk dimatikan agar tidak ada animasi serentak. Mode performa "Extreme" mematikan semua animasi CSS (v2.5.5).

**Auto-hide** `[sumber: kode, ui/svelte/weg/state/hidden.svelte.ts; changelog]`
- `Never`: selalu tampil. `Always`: sembunyi kecuali mouse di tepi atau webview dock sedang fokus. `OnOverlap`: sembunyi hanya bila jendela fokus menimpa dock (dan mouse tidak di tepi, dan dock tidak fokus).
- Selalu tampil saat item sedang di-drag; tidak sembunyi saat berpindah workspace; dimatikan di layar sentuh primer.
- Jeda tampil/sembunyi (100/800 ms) mencegah kedip.
- Muncul otomatis bila ada jendela meminta perhatian (lihat `revealOnAttention`).

**Item khusus**
- Tombol "tampilkan desktop" (plugin), tombol menu mulai (ikon bisa kustom), tempat sampah (isi/kosong, kosongkan lewat menu), tombol daya, kartu media (`Media`), plugin jam/jaringan/baterai/volume/notifikasi/tray/keyboard pada dock (v2.8.0) `[sumber]`.

### 2.4 Toolbar (Fancy Toolbar)

Nilai bawaan `FancyToolbarSettings` `[sumber]`: `enabled` true, `itemSize` 16, `padding` 8, `margin` 0, `position` Top (Top/Bottom), `hideMode` Never, `delayToShow` 100, `delayToHide` 800, `showOnShellFocus` true. Tinggi total = `itemSize + 2*padding + 2*margin` (= 32 px pada bawaan, sama dengan tinggi bar Mashell 32 px di UI-SPEC `[analisis agent]`).

Susunan awal `[sumber: state/application/toolbar_items.rs]`:
- Kiri: menu pengguna, separator "|", nama aplikasi fokus, "-", judul jendela fokus.
- Tengah: kalender/jam (popup kalender).
- Kanan: system tray, pemilih layout keyboard, bluetooth, jaringan, media, daya, notifikasi, pengaturan cepat.

Modul tersedia: CPU, RAM, GPU, disk, jaringan (plugin pemakaian sumber daya), workspace (titik, bernama, bernomor), aplikasi fokus, judul fokus, tombol daya, tray (ikon bisa di-pin, urutan disimpan Seelen sendiri sejak v2.8.12), keyboard selector (menampilkan IME aktif), bluetooth (baterai perangkat), jaringan (captive portal "Sign in"), media, notifikasi, quick settings (HDR, mode terang/gelap, Night Light, hotspot, kecerahan). Format tanggal bawaan global: `ddd D MMM, hh:mm A` (MomentJS) dan awal pekan Senin `[sumber: Default Settings]`.

Plugin toolbar: item punya `template` (fungsi JS), `render` (canvas), `tooltip`, `badge`, `onClick`, `onWheelUp/Down`, `style`, `remoteData`. Catat saja, tidak dikerjakan Mashell `[sumber: toolbar_items.rs]`.

Perilaku lain: aksi sudut layar (v2.5.0), warna dinamis menurut aplikasi fokus (v2.2.0), `Fancy toolbar` mengosongkan ruang kerja lewat appbar (isu #1644, #1593, #2055 terkait ruang tidak dihitung) `[sumber]`.

### 2.5 Apps Menu (launcher)

- Widget `@seelen/apps-menu`, overlay, satu instance, `hidden` dari daftar widget. Satu pengaturan: `defaultView` dengan pilihan `favorites` (bawaan) atau `all` `[sumber: widgets/apps-menu/metadata.yml]`. Pintasan `Win` (readonly, sistem) memicunya `[sumber]`.
- Isi: aplikasi, berkas, pencarian web, dan sejak v2.8.9 halaman Pengaturan Windows + Control Panel dengan nama sesuai bahasa sistem. Efek akrilik opsional (v2.5.2). "Pin to dock" dari menu (v2.5.5). Perbaikan: crash saat mencari bila item terlalu banyak (v2.7.1) `[sumber: changelog]`.
- **Dock tidak boleh disembunyikan saat Apps Menu terbuka** (perbaikan v2.7.0) `[sumber]`.

### 2.6 Jendela Pengaturan

Satu jendela terpadu (`@seelen/settings`, lazy, pintasan Win+K). Modul di kode `[sumber: src/ui/react/settings/modules]`: Home (berita, toko), General (warna/aksen, performa), Resources (tema, wallpaper, paket ikon, plugin, widget, paket suara), Shortcuts, By Monitor (pengaturan per monitor dan per workspace), Apps Configurations (aturan per aplikasi), Security, Extras (event musiman, sesi), Developer (ikon ter-cache, palet warna, debug widget). Tiap widget mendeklarasikan pengaturannya di `metadata.yml` (tipe `select` dst.) dan Settings membuat formnya. Tombol "reset ke bawaan" per widget (v2.5.9). Batas min/max pada semua input angka agar tidak merusak tata letak (v2.7.0).

Pengaturan global (`Settings`) dan nilai bawaan `[sumber: Default for Settings]`:

| Kunci | Bawaan | Arti |
|---|---|---|
| `activeThemes` | `["@default/theme"]` | tema aktif, urutan prioritas |
| `activeIconPacks` | `["@system/icon-pack"]` | paket ikon |
| `language` | bahasa sistem (jatuh ke `en`) | 70+ bahasa |
| `dateFormat` | `ddd D MMM, hh:mm A` | |
| `startOfWeek` | Monday | Monday/Sunday/Saturday |
| `updater.channel` | Release | Release/Beta/Nightly |
| `hardwareAcceleration` | true | |
| `unstableOptimizations` | false | process-per-site, bisa crash |
| `pollingInterval` | 3 detik (minimal 1) | CPU/RAM/jaringan |
| `performanceMode.default` | Disabled | |
| `performanceMode.onBattery` | Minimal | matikan animasi jendela dan efek berat |
| `performanceMode.onEnergySaver` | Extreme | matikan semua animasi |
| `suspendOnGameMode` | false | |
| `streamingMode` | false | samarkan data pribadi |
| `backupSyncEnabled` | true | |
| `drpc` | false | Discord rich presence |
| `devTools` | false | |
| `seasonEvents` | true | tema/wallpaper musiman |

Pengaturan simpan: `settings.json` (+ `_shortcuts.json` dan `_by_app.yml` terpisah, tulis dengan kunci berkas) `[sumber: Settings::load/save]`. Item dock di `weg_items.yml`, toolbar di `toolbar_items.yml` `[sumber]`.

### 2.7 Perilaku sistem

- **Layar penuh**: dianggap layar penuh bila tanpa `WS_THICKFRAME` dan persegi jendela (tepi dalam) menutupi monitor dengan toleransi 1 px (Electron menggeser 1 px saat kehilangan fokus) `[sumber: kode, windows_api/mod.rs is_fullscreen]`. Riwayat: maksimal terdeteksi sebagai layar penuh (#1019, v2.3.11), dock/toolbar tidak di atas setelah keluar layar penuh (v2.7.0, v2.7.2), status layar penuh dihapus dari jendela latar saat foreground berganti (v2.8.0).
- **Cloaked**: jendela dianggap tersembunyi bila `DWM_CLOAKED_APP/SHELL/INHERITED` `[sumber: kode]`.
- **Multi-monitor**: dock dan toolbar berinstance per monitor (`ReplicaByMonitor`), pengaturan per monitor (`monitorsV3`), auto-hide logika multi-monitor (v2.8.0/v2.8.x), Power Menu terbelah antar monitor sempat bug (#1338).
- **Desktop virtual**: workspace per monitor, grid workspace (v2.8.2), viewer Win+Tab, jendela "pinned" ke semua desktop lewat flag aplikasi `vd-pinned`.
- **Task switcher**: pengganti Alt+Tab dengan thumbnail live (Alt+Tab, Alt+Shift+Tab, Alt+Ctrl+Tab), opsi hanya monitor/workspace aktif `[sumber: widgets/task-switcher/metadata.yml]`.
- **Autostart**: tugas terjadwal oleh layanan (butuh elevasi). Isu: #723 ("kenapa tidak jalan saat startup", 10 komentar), #367 ("fungsi boot sering gagal") `[sumber: isu, hanya judul]`.
- **Pembaruan**: kanal Release/Beta/Nightly, pembaruan unduhan resource (tema dll), juga lewat Microsoft Store (tidak ada di LTSC) `[sumber: README, Settings]`.
- **Keluar darurat**: Ctrl+Win+Alt+K menghentikan Seelen; Ctrl+Win+Alt+R merestart GUI `[sumber: changelog v2.4.0/2.4.4]`. Padanan Mashell: Ctrl+Alt+Q (D17).
- **Cache ikon**: ada tab developer "CachedIcons" dan paket ikon (`@system/icon-pack` bawaan, pengguna bisa buat paket lewat Icon Editor). Ikon browser profil kustom menggantikan ikon exe (v2.5.5). Isu ikon basi: #1309 ("dock memakai ikon basi untuk .lnk"), #1138 (ikon rusak di menu dock) `[sumber: isu, judul]`.
- **WebView2 di Windows 10**: runtime ikut installer `setup.exe` di Windows 10 `[sumber: README baris 210]`. Isu #2080: widget gagal bila WebView2 runtime auto-update saat Seelen jalan; #1914: aplikasi keluar saat start di lingkungan lambat karena pengecekan 3 detik. Tidak relevan bagi Mashell (tanpa webview), dicatat hanya sebagai bukti pengaruh.

### 2.8 Tema, plugin, widget (catat saja)

Tema berbasis CSS + variabel per tema (`byTheme`), dua tema bawaan (`default`, `bubbles`); paket ikon; paket suara; widget pihak ketiga dengan izin per perintah (lapisan keamanan v2.5.2); plugin WM dan toolbar dalam JS. Semua di luar lingkup Mashell (kecuali tema warna sederhana di Tahap 4) `[analisis agent]`.

## 3. DAFTAR PERIKSA

Format: `- [ ] [SEELEN-nnn] P# | status-di-kode | deskripsi`. Status dibaca dari src/ dan ui/ (versi 0.1.3).

### Tampilan
- [ ] [SEELEN-001] P1 | sebagian | Tinggi bar 32 px dan dock berjarak mengambang dari tepi (margin) mengikuti nilai Seelen (bar: item 16 + padding 8x2; dock: ikon 40 + padding 8x2 + margin 8). Bar sudah 32 px; margin dock dan ukuran ikon perlu dicocokkan dan dibuat konfigurasi. `[analisis agent]`
- [ ] [SEELEN-002] P1 | ada | Penanda titik di bawah ikon untuk aplikasi berjalan; penghitung jendela untuk grup > 1 (Seelen: `showInstanceCounter` bawaan true).
- [ ] [SEELEN-003] P2 | belum | Label judul jendela di dock sebagai opsi (Seelen bawaan mati).
- [ ] [SEELEN-004] P2 | belum | Kartu media di dock (judul terpotong elipsis, sebelumnya/jeda/berikutnya, sampul) sesuai UI-SPEC; Seelen punya item `Media` dan kontrol di pratinjau. Tahap 4.
- [ ] [SEELEN-005] P2 | ada | Tempat sampah dengan ikon kosong/isi; Seelen menambah menu klik kanan "Kosongkan tempat sampah". Menu klik kanan belum ada.
- [ ] [SEELEN-006] P3 | belum | Tombol "tampilkan desktop" sebagai item dock/bar (Seelen: plugin `weg-show-desktop`, di kiri dock secara bawaan).
- [ ] [SEELEN-007] P3 | belum | Separator antar kelompok item dock (Seelen v2.8.0).
- [ ] [SEELEN-008] P2 | belum | Posisi dock dapat dipilih (bawah/atas/kiri/kanan) dan mode `MinContent` vs `FullWidth`. Satu posisi (bawah, lebar mengikuti isi) cukup untuk v1.

### Animasi
- [ ] [SEELEN-009] P2 | belum | Animasi ikon masuk/keluar (Seelen: 240 ms cubicOut, skala+fade+penciutan lebar) tanpa timer saat idle; matikan saat start awal (Seelen: 600 ms pertama).
- [ ] [SEELEN-010] P2 | belum | Animasi hover ikon (sorot latar). Isu permintaan Seelen #235 "Dock, app hover highlight" (tutup) `[sumber]`.
- [ ] [SEELEN-011] P2 | belum | Animasi slide masuk/keluar saat auto-hide dengan jeda tampil 100 ms dan sembunyi 800 ms (nilai bawaan Seelen) agar tidak kedip.
- [ ] [SEELEN-012] P3 | n/a | Seelen mematikan semua animasi pada mode performa Extreme dan Minimal saat baterai. Padanan Mashell: satu kunci `animations = false`, dan ikuti `SPI_GETCLIENTAREAANIMATION` `[perlu uji]`.

### Input (mouse/keyboard/sentuh)
- [ ] [SEELEN-013] P1 | ada | Klik: buka bila belum jalan, aktifkan bila jalan, klik berulang berganti melingkar (D36).
- [ ] [SEELEN-014] P1 | belum | Klik ulang pada satu jendela di depan = minimize (Tahap 3b). Seelen/taskbar asli melakukannya.
- [ ] [SEELEN-015] P1 | belum | Klik kanan ikon: jump list, pin/unpin, buka jendela baru, tutup jendela (Tahap 3c).
- [ ] [SEELEN-016] P2 | belum | Klik tengah: buka instance baru (bawaan Seelen) atau tutup, bisa dipilih.
- [ ] [SEELEN-017] P2 | belum | Ctrl+klik pada grup berjendela banyak selalu siklus; klik biasa memunculkan pratinjau bila diaktifkan.
- [ ] [SEELEN-018] P2 | belum | Drag urut ulang ikon, dengan dock tidak menyembunyikan diri selama drag (perbaikan Seelen v2.8.0). Perlu D34 "urutan tetap": drag menyimpan urutan pin.
- [ ] [SEELEN-019] P2 | belum | Win+1..0 meluncurkan/memfokuskan item ke-N. Mashell tidak boleh merebut Win+angka dari Explorer bila taskbar asli masih ada `[perlu uji]` (RegisterHotKey dengan Win gagal bila dipakai shell).
- [ ] [SEELEN-020] P3 | belum | Roda mouse pada ikon (mis. siklus jendela atau volume) — Seelen hanya di plugin toolbar (`onWheelUp/Down`).
- [ ] [SEELEN-021] P2 | belum | Auto-hide dimatikan di layar sentuh (Seelen v2.7.0) dan drag tak terpicu oleh derau touchpad (v2.7.0).

### Cache dan data
- [ ] [SEELEN-022] P1 | ada | Cache ikon di disk, dibuat proses anak (D20/D34). Tambahan Seelen: ikon dock tidak basi saat `.lnk` berubah (isu #1309): bandingkan mtime `.lnk` dan target, bukan hanya path.
- [ ] [SEELEN-023] P2 | belum | Ikon untuk non-pin dan PWA memakai ikon sebenarnya, bukan huruf awal (Seelen memakai paket ikon dan ikon profil browser).
- [ ] [SEELEN-024] P2 | belum | Resolusi ulang path aplikasi UWP/MSIX yang berubah tiap versi paket (Seelen `resolve_msix_paths`). Di LTSC tidak ada Store, jadi prioritas rendah di PC Andra, tetap perlu untuk pengguna lain.
- [ ] [SEELEN-025] P3 | belum | Impor pin dari taskbar Windows sekali pada jalan pertama (Seelen melakukannya, jalur: `User Pinned\TaskBar`) `[perlu uji]` di LTSC.
- [ ] [SEELEN-026] P2 | sebagian | Pin tersimpan terpisah dari konfigurasi pengguna (Q17); Seelen memakai berkas terpisah (`weg_items.yml`) dan menulis ulang tanpa menyentuh settings.

### Pengaturan
- [ ] [SEELEN-027] P1 | belum | Pengaturan terpadu (Q21) dengan: posisi, ukuran, margin, padding, spasi item, mode sembunyi, jeda tampil/sembunyi, penghitung, label, visibilitas item non-pin, aksi klik tengah. Nilai bawaan lihat tabel bagian 2.3.
- [ ] [SEELEN-028] P2 | belum | Tombol "reset ke bawaan" per bagian (Seelen v2.5.9) dan batas min/max pada semua angka (v2.7.0).
- [ ] [SEELEN-029] P2 | belum | Format jam dan awal pekan dapat diatur (bawaan Seelen: `ddd D MMM, hh:mm A`; Mashell UI-SPEC: "Thursday 24 Dec, 01:59").
- [ ] [SEELEN-030] P2 | belum | Interval polling CPU/RAM dapat diatur (Seelen bawaan 3 s, minimal 1 s; Mashell 1 s).
- [ ] [SEELEN-031] P3 | belum | Bahasa antarmuka (Seelen 70+ bahasa). Minimal Indonesia/Inggris `[analisis agent]`.
- [ ] [SEELEN-032] P2 | belum | Pilihan "tampilkan dock saat Apps Menu terbuka" jangan memicu sembunyi (perbaikan Seelen v2.7.0).

### Kasus tepi
- [ ] [SEELEN-033] P1 | belum | Layar penuh: hitung sebagai layar penuh hanya bila tanpa `WS_THICKFRAME` dan menutupi monitor (toleransi 1 px), bukan jendela maksimal (Seelen #1019). Dock/bar tidak boleh menimpa game.
- [ ] [SEELEN-034] P1 | belum | Setelah keluar layar penuh, naikkan lagi topmost dock dan bar (Seelen v2.7.0 dan v2.7.2; #1327 dock muncul sebentar sebelum menutup).
- [ ] [SEELEN-035] P1 | belum | Explorer restart: daftar ulang appbar dan topmost (`TaskbarCreated`); Seelen kehilangan ruang layar setelah Explorer restart (v2.8.13, #2055) dan tray hilang (#1885).
- [ ] [SEELEN-036] P1 | belum | Pulihkan taskbar bila Mashell keluar/crash (D26). Seelen punya guard otomatis; isu serupa: "Quitting Seelen-UI leaves Auto Hide Taskbar enabled" (#137).
- [ ] [SEELEN-037] P2 | belum | Jendela yang tidak boleh tampil: tool window, cloaked, tanpa judul, dimiliki jendela lain (ada di `window_filter`). Tambah: jendela UWP "ApplicationFrameHost" yang cloaked, bagian Settings.
- [ ] [SEELEN-038] P2 | belum | Prompt UAC dari latar belakang terlihat di dock (Seelen #1980) karena taskbar asli disembunyikan penuh. Jalur UAC ada di desktop aman, jadi `[belum terverifikasi]` apakah relevan tanpa elevasi.
- [ ] [SEELEN-039] P2 | belum | Jump list dengan tujuan di jaringan tak terjangkau tidak boleh membekukan dock (Seelen #2121). Baca jump list di thread terpisah dengan timeout.
- [ ] [SEELEN-040] P3 | belum | DPI/monitor berubah (`WM_DISPLAYCHANGE`/`WM_DPICHANGED`): posisikan ulang. Seelen #262 (skala 175% dock tak muncul), #1797 (200% double scaling di switcher).

### Aksesibilitas
- [ ] [SEELEN-041] P2 | belum | Navigasi keyboard ke dock (fokus, panah, Enter) dan tooltip nama ikon; saat ini tidak ada tooltip. Tooltip Seelen memakai widget sendiri yang bisa dipakai ulang (`@seelen/tooltip`, v2.5.8).
- [ ] [SEELEN-042] P3 | belum | Hormati mode kontras tinggi dan skala teks Windows `[analisis agent]`.

### Performa/RAM
- [ ] [SEELEN-043] P1 | ada | Tanpa timer animasi saat idle; satu timer 1 detik untuk bar. Seelen: sumber utama CPU idle adalah polling dan tangkapan pratinjau (#1953, #1391). Pertahankan berbasis peristiwa.
- [ ] [SEELEN-044] P1 | belum | Pratinjau jendela: gunakan thumbnail DWM (`DwmRegisterThumbnail`) bukan tangkapan bitmap, agar RAM nol dan DWM yang menggambar (cara Seelen sejak v2.8.11). Satu jendela pratinjau yang dibuat lazy dan disembunyikan.
- [ ] [SEELEN-045] P2 | belum | Mode "hemat" mengikuti baterai/Game Mode: matikan animasi dan polling (Seelen: performa Minimal pada baterai).
- [ ] [SEELEN-046] P2 | n/a | Seelen menunda semua webview di Game Mode (`suspendOnGameMode`). Mashell tanpa webview, tapi bisa menghentikan timer bar saat layar penuh.

### Ketahanan
- [ ] [SEELEN-048] X | n/a | Suntikan `sluhk.dll` ke `explorer.exe` untuk menekan taskbar. Alasan X: butuh elevasi layanan dan berisiko; isu #1968 melaporkan Explorer crash di Windows 10 karena dock menyembunyikan taskbar dalam loop tanpa henti.
- [ ] [SEELEN-049] X | n/a | Badge overlay icon lintas proses lewat hook di service dan basis data WPN. Alasan X: butuh hak admin dan basis data tak terdokumentasi.
- [ ] [SEELEN-050] X | n/a | Tiling window manager, wallpaper manager, plugin/widget pihak ketiga, tema CSS, sinkron cloud, Discord rich presence, event musiman. Alasan X: di luar lingkup (AGENTS bagian 8) dan boros RAM.
- [ ] [SEELEN-051] P2 | belum | Pintasan darurat dan restart: Mashell punya Ctrl+Alt+Q; Seelen memakai Ctrl+Win+Alt+K (hentikan) dan Ctrl+Win+Alt+R (restart GUI). Tambah satu pintasan restart.
- [ ] [SEELEN-052] P2 | belum | Argumen CLI untuk hentikan/restart (Seelen `slu quit`, `slu restart`); Mashell punya `--restore-taskbar` direncanakan.

## 4. API dan teknik Windows 10

- **Thumbnail live**: `DwmRegisterThumbnail` / `DwmUpdateThumbnailProperties` / `DwmUnregisterThumbnail`, `dwmapi.dll`, Windows Vista ke atas. Jendela tujuan harus milik proses pemanggil (atau desktop), kedua jendela top-level, dan harus di-unregister dari proses yang sama `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail]`. Jebakan: jendela proses elevated `[perlu uji]` (sumber tidak membahas).
- **Cloaked**: `DwmGetWindowAttribute(DWMWA_CLOAKED)` tidak didukung di Windows 7 ke bawah, nilai `DWM_CLOAKED_APP 0x1`, `SHELL 0x2`, `INHERITED 0x4` `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute]`. `DWMWA_WINDOW_CORNER_PREFERENCE` khusus Windows 11 build 22000 (dilarang bagi Mashell).
- **Jump list (baca punya aplikasi lain)**: `ICustomDestinationList` hanya untuk menyusun list milik sendiri, Windows 7+ `[sumber: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-icustomdestinationlist]`. Seelen membaca file jump list dan memakai interface internal `IAutomaticDestinationList` (varian Windows 7/8 dan Windows 10 build 10547+) `[sumber: kode Seelen, jump_lists/application/windows/pinning.rs]`, tidak terdokumentasi `[belum terverifikasi]` untuk stabilitas di 19044 `[perlu uji]`.
- **Overlay icon / progress / thumbnail toolbar**: `ITaskbarList3` (Windows 7), butuh pesan `TaskbarButtonCreated`. Overlay per grup, satu terakhir saja yang tampil `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions]`. Aplikasi lain mengirim ke taskbar asli, jadi pihak shell pengganti tidak menerimanya tanpa hook `[analisis agent]`.
- **Flashing**: `FlashWindow` / `HSHELL_FLASH` lewat `RegisterShellHookWindow` `[sumber: https://learn.microsoft.com/en-us/windows/win32/shell/taskbar]` (halaman hanya menyebut `FlashWindow`; `HSHELL_FLASH` `[belum terverifikasi]`).
- **Layar penuh**: lihat bagian 2.7 (heuristik Seelen), dan `SHQueryUserNotificationState`, `ABN_FULLSCREENAPP` di RISET-FITUR.md bagian 5.
- **Autostart tanpa admin**: `HKCU\...\Run` (D27) berlawanan dengan Seelen yang memakai Task Scheduler berelevasi. `[analisis agent]`: Run key cukup dan tanpa admin; tidak ada penundaan seperti tugas terjadwal tapi Windows menunda aplikasi Run key beberapa detik setelah desktop muncul `[perlu uji]`.
- **WPN (badge notifikasi)**: basis data `wpndatabase.db` mode WAL, skema stabil sejak Windows 10 1607, tidak terdokumentasi `[sumber: komentar kode Seelen wpn_service.rs]`.

## 5. Jebakan dari proyek lain (isu Seelen)

Judul isu terbaca lewat pencarian REST (`gh api search/issues`); isi isu tidak bisa dibuka dari sandbox (akses repo ditolak), jadi detail di bawah hanya dari judul dan changelog `[belum terverifikasi: isi isu]`. Semua tautan: `https://github.com/eythaann/Seelen-UI/issues/<nomor>`.

| Tema | Isu | Pelajaran untuk Mashell |
|---|---|---|
| RAM/CPU | #2044, #1827, #1081, #1888 (waveform membuat memori WebView naik terus), #1953 (CPU tinggi karena tangkapan pratinjau sering + update tray, v2.8.10), #1391 (CPU naik setelah 2.5.0), #1628 (CPU ~500% setelah layar mati otomatis), #1136 (CPU melonjak saat screensaver), #1344 (I/O disk terus-menerus, merusak SSD) | Hindari polling, hindari tulis disk berkala; uji layar mati/screensaver/idle panjang |
| Kebocoran | #2149 (cache ikon tray tumbuh tanpa batas), #2129 (346 ribu berkas PNG di %TEMP%, 3,7 GB dalam 3 hari), #2146 (popup bluetooth membocorkan handle) | Cache ikon wajib punya batas dan pembersihan; ukur handle count, bukan hanya RAM |
| Dock tidak muncul | #727, #916, #457 ("Can't see apps on taskbar"), #262 (skala 175%), #19 (tak responsif pada 2+ monitor) | Selalu ada jalur diagnosis; log jelas |
| Auto-hide macet | #1972 (state machine auto-hide macet permanen karena id monitor beku), #1993 (toolbar Always tak bisa dimunculkan saat jendela maksimal di depan), #1644 (toolbar tak dihitung saat maksimalkan), #1593 (toolbar menutupi ikon desktop) | State auto-hide harus murni dan dites; selalu sediakan jalan keluar (hotkey) |
| Layar penuh | #59, #1327, #179 ("aplikasi layar penuh perlu dua klik untuk dibuka lagi") | Uji keluar-masuk layar penuh |
| Explorer/tray | #762 (UI hilang setelah kunci/tidur), #1885 (ikon tray hilang saat restart bila aplikasi mengabaikan TaskbarCreated), #2005 (explorer error "Class not registered" saat boot), #1968 (loop sembunyikan taskbar membuat Explorer crash di Windows 10) | Jangan menyembunyikan taskbar dalam loop; pulihkan setelah sleep/lock (WM_WTSSESSION_CHANGE, WM_POWERBROADCAST) |
| Ikon | #544 (ikon tray salah, 16 komentar), #1309 (ikon .lnk basi), #1138 (ikon rusak di menu dock), #1113 (merusak ikon pin di taskbar asli) | Kunci cache menurut target + mtime |
| LTSC | #103 ("tidak jalan di LTSC 21H2", tutup), #1304 ("title bar Tauri tak terduga", 18 komentar) | Uji di LTSC 19044 sebelum rilis |
| Flicker | #2107 (seluruh layar berkedip saat power menu dibuka), #1808 (Win+Tab ditahan memicu toggle viewer), #2147 (klik cepat pada popup menutup lalu membuka lagi) | Debounce toggle popup, jangan buka/tutup ganda |
| Animasi vs klik | #992 (ikon toolbar butuh dua klik karena animasi menggeser), #1490 (klik tunggal malah memicu drag saat panel terkunci) | Hitbox harus stabil selama animasi; ambang jarak sebelum drag |
| Jump list | #2121 (share jaringan tak terjangkau membuat klik diabaikan) | Thread dan timeout |
| Autostart | #723, #367, #1406 | Verifikasi Run key setelah login, tulis log boot |
| Multi-monitor | #1512 (duplikasi instance saat jendela pindah antar layar), #1893 (grup per monitor), #1082 (layar sekunder reset saat DRM video) | Bukan prioritas (monitor tunggal) |
| Fitur diminta | #1990 (jump list), #2118 (hot corner), #2141 (preload popup supaya tidak ada jeda), #1471 (polling rate), #235 (hover highlight) | Daftar pemanis P3 |

## 6. Pertimbangan untuk Mashell

- **RAM (D2, D16, ROADMAP target < 80 MB)**: pelajaran paling berguna dari Seelen adalah sumber RAM/CPU-nya (satu WebView per widget, tangkapan pratinjau, polling, cache PNG). Mashell sudah di jalur yang benar (Private 11 MB, D20). Anggaran yang perlu dijaga: pratinjau jendela (pakai DWM thumbnail, bukan bitmap), jendela Pengaturan (lazy, Q21), popup menu klik kanan (Q: `PopupWindow` Slint vs jendela kecil).
- **Bertabrakan dengan D5/D26/Q15**: Seelen menutup celah tray lewat widget tray dan menyuntik DLL. Mashell tanpa admin tidak bisa meniru penyembunyian taskbar permanen tanpa celah (hover tepi, window alert). D26 memakai `SW_HIDE` + auto-hide; isu #1968 menunjukkan risiko loop saat menyembunyikan taskbar berulang. Rekomendasi uji: sembunyikan sekali, daftarkan ulang hanya pada `TaskbarCreated`, jangan polling `[analisis agent]`.
- **Q19 (auto-hide)**: nilai bawaan Seelen untuk dock adalah `OnOverlap` dan toolbar `Never`; Mashell berencana bawaan "selalu tampil" (D37 opsional). Delay 100/800 ms patut dipakai sebagai titik awal. Perilaku tambahan yang memengaruhi desain: selalu tampil saat drag, saat Apps Menu terbuka, dan saat ada permintaan perhatian.
- **D34/D36**: urutan siklus di Seelen berdasarkan jendela terakhir diklik cepat, jendela aktif, lalu urutan dock; Mashell memakai urutan HWND tetap. Ada beda kecil: Seelen memilih jendela dengan fokus terakhir paling baru bila aplikasi belum aktif. Pertimbangkan untuk klik pertama (D36 sudah "jendela paling atas").
- **Q21/Q22/Q23**: `defaultView` Apps Menu Seelen = `favorites`, mendukung usul Andra (tampilan awal pin). Pengaturan Seelen dipecah per widget dengan formulir otomatis dari berkas deklarasi; Mashell bisa meniru model data: satu daftar kunci + bawaan di satu tempat sehingga config.toml dan GUI memakai sumber yang sama.
- **D27 (autostart)**: Run key tanpa admin sudah lebih sederhana daripada tugas terjadwal berelevasi Seelen. Pastikan juga hentikan autostart dengan jelas.
- **Ikon**: Seelen memakai paket ikon dan editor; Mashell cukup cache dari proses anak. Perbaiki kasus ikon basi.
- Lisensi: Seelen GPL (sama dengan Mashell GPL-3.0-only) tapi tetap jangan salin kode/aset, hanya perilaku.

## 7. Usul pertanyaan terbuka untuk Andra

- **Pratinjau jendela di dock**: pakai thumbnail DWM langsung (live, RAM kecil) atau tanpa pratinjau di v1? Pilihan: live DWM / tanpa pratinjau / hanya judul jendela.
- **Hitbox dan auto-hide topbar**: apakah bar ikut bisa sembunyi otomatis atau hanya saat layar penuh?
- **Klik tengah pada ikon dock**: buka instance baru (bawaan Seelen) atau tutup jendela?
- **Pintasan Win+angka untuk dock**: perlu, dengan risiko bentrok dengan Explorer?
- **Impor pin dari taskbar Windows** saat pertama jalan: ya/tidak?
- **Bahasa antarmuka**: hanya Indonesia, atau Indonesia + Inggris?

## 8. Sumber (diakses 27 Des 2026)

- Resmi/komunitas — halaman rilis: https://seelen.io/apps/seelen-ui/releases/ (daftar versi dan tanggal)
- Resmi — halaman produk: https://seelen.io/apps/seelen-ui (fitur, ketersediaan Store; tidak menyebut lisensi)
- Kode — clone dangkal https://github.com/eythaann/Seelen-UI, commit 23 Des 2026, berkas: `changelog.md`, `libs/core/src/state/settings/mod.rs`, `libs/core/src/state/weg_items.rs`, `libs/core/src/state/toolbar_items.rs`, `src/static/widgets/*/metadata.yml`, `src/ui/svelte/weg/*`, `src/background/system_modules/app_previews/*`, `src/background/platform/startup`, `src/hook_dll/src/taskbar_guard.rs`
- Komunitas — isu: pencarian REST https://api.github.com/search/issues?q=repo:eythaann/Seelen-UI (judul saja)
- Resmi Microsoft: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail , https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute , https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-icustomdestinationlist , https://learn.microsoft.com/en-us/windows/win32/shell/taskbar-extensions , https://learn.microsoft.com/en-us/windows/win32/shell/taskbar
