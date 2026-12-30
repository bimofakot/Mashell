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
