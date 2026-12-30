# Seelen UI — Daftar Periksa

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

