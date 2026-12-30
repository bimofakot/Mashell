# Seelen UI — Peta Perilaku (Lanjutan)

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

