# Perbandingan Shell Lain — Daftar Periksa

## 3. DAFTAR PERIKSA

Prioritas P1 = standar minimum yang diharapkan pengguna. Status dibaca dari kode (0.1.3).

### Tampilan
- [ ] [BAND-001] P1 | sebagian | Dock mengambang dengan jarak dari tepi layar dan sudut membulat; Command Palette Dock dan Nexus menyediakan beberapa ukuran. Mashell: satu ukuran, perlu margin dan ukuran ikon dikonfigurasi.
- [ ] [BAND-002] P1 | ada | Penanda titik aplikasi berjalan dan penghitung grup (Nexus/macOS/Seelen).
- [ ] [BAND-003] P1 | belum | Penanda "memerlukan perhatian" (flashing) pada ikon: warna atau animasi ringan (taskbar asli, YASB `flashing`).
- [ ] [BAND-004] P2 | belum | Ukuran dock Default vs Compact (Command Palette Dock) atau satu skala ukuran ikon terkonfigurasi.
- [ ] [BAND-005] P2 | belum | Posisi dock/bar lain selain bawah/atas (YASB `edge`, ExplorerPatcher kiri/kanan). v1 cukup satu posisi; simpan nilai posisi di config untuk masa depan.
- [ ] [BAND-006] P3 | belum | Material latar: transparan solid saja (akrilik butuh API tak terdokumentasi, ROADMAP "ditunda"); YASB `backdrop` blur butuh Windows 11, tidak berlaku di 21H2.
- [ ] [BAND-007] P3 | belum | Tombol "Tampilkan desktop" di ujung dock atau bar (taskbar asli, Seelen, ExplorerPatcher).

### Animasi
- [ ] [BAND-008] P2 | belum | Animasi slide atau fade saat auto-hide dengan durasi bisa diatur (YASB: slide 200 ms, fade, none).
- [ ] [BAND-009] P3 | belum | Magnifikasi ikon saat hover (macOS, RocketDock, Nexus). Biaya render software: tidak di v1 `[analisis agent]`.
- [ ] [BAND-010] P3 | belum | Animasi pantul/peluncuran saat membuka aplikasi (macOS, Nexus). Hanya pemanis; wajib berhenti saat selesai agar tak ada timer idle.
- [ ] [BAND-011] P2 | belum | Satu pengaturan global mematikan semua animasi dan menghormati pengaturan animasi Windows `SPI_GETCLIENTAREAANIMATION` `[perlu uji]`.
- [ ] [BAND-012] P2 | belum | Animasi masuk/keluar ikon saat aplikasi dibuka/ditutup, tanpa animasi pada start awal.

### Input (mouse/keyboard/sentuh)
- [ ] [BAND-013] P1 | ada | Klik ikon: buka/aktifkan/siklus jendela (D36).
- [ ] [BAND-014] P1 | belum | Klik ulang pada jendela di depan = minimize (YASB `activate`, taskbar asli); `focus` tidak pernah meminimalkan (untuk drop file).
- [ ] [BAND-015] P1 | belum | Klik kanan: menu jump list + pin/unpin + buka jendela baru + tutup (taskbar asli, Seelen, YASB).
- [ ] [BAND-016] P1 | belum | Tutup jendela bertahap: `WM_CLOSE`, bila macet pesan close lagi, lalu EndTask (YASB `close`).
- [ ] [BAND-017] P2 | belum | Klik tengah = buka instance baru (taskbar asli); opsi tutup (Seelen, Windhawk).
- [ ] [BAND-018] P2 | belum | Shift+klik instance baru, Ctrl+Shift+klik admin (taskbar asli) `[belum terverifikasi]`.
- [ ] [BAND-019] P2 | belum | Drag urut ulang ikon pin; drag berkas ke ikon membuka berkas dengan aplikasi itu; drag berkas ke dock membuat pin (Command Palette Dock: bookmark).
- [ ] [BAND-020] P2 | belum | Navigasi keyboard di dock (Command Palette Dock: Win+Alt+J, panah, Enter/Space, Ctrl+K menu, Esc keluar).
- [ ] [BAND-021] P2 | belum | Win+angka meluncurkan item ke-N (taskbar asli, Seelen). Bentrok dengan Explorer bila taskbar asli masih berjalan.
- [ ] [BAND-022] P2 | ada | Launcher: Alt+Space buka/tutup, Esc tutup, ketik langsung mencari, Enter membuka (PowerToys Run, Flow Launcher).
- [ ] [BAND-023] P2 | belum | Launcher: Ctrl+Shift+Enter buka sebagai admin, Ctrl+Shift+E buka folder, Tab ke tombol konteks (PowerToys Run) `[sumber]`.
- [ ] [BAND-024] P2 | belum | Launcher: abaikan hotkey saat aplikasi layar penuh (PowerToys Run "ignore in full-screen").
- [ ] [BAND-025] P3 | belum | Launcher: pilih monitor tampil (utama/kursor/jendela fokus) (PowerToys Run). Monitor tunggal dulu.
- [ ] [BAND-026] P2 | belum | Peek: pratinjau hover dengan "pudarkan desktop" (YASB `peek`, Aero Peek) `[perlu uji]` pada 19044.

### Cache dan data
- [ ] [BAND-027] P1 | ada | Ikon di cache disk, pembaruan di proses anak (D20); YASB memberi `iconRevision` supaya ikon yang selesai dimuat memperbarui tampilan tanpa me-reload semua.
- [ ] [BAND-028] P2 | belum | Id aplikasi berstrata: AUMID, lalu path (+argumen), lalu hwnd (YASB). Dasar untuk Q18.
- [ ] [BAND-029] P2 | belum | Pin dan urutan di berkas terpisah dari konfigurasi pengguna (YASB: `%LOCALAPPDATA%\YASB\services\taskbar\pins.json` terpisah dari `config.yaml`). Menjawab Q17.
- [ ] [BAND-030] P2 | belum | Berkas konfigurasi di-watch dan dimuat ulang tanpa restart, konfigurasi salah tidak menjatuhkan yang berjalan (YASB). Mashell: cukup muat ulang saat Pengaturan menyimpan.
- [ ] [BAND-031] P2 | sebagian | Log dirotasi (YASB: 1 MB, 5 arsip). Cek `log.rs` Mashell: belum ada rotasi `[perlu uji]`.
- [ ] [BAND-032] P3 | belum | Daftar "terbaru/sering dipakai" di launcher dan dock (macOS "recent apps", Start Windows 10).

### Pengaturan
- [ ] [BAND-033] P1 | belum | Pengaturan terpadu dengan pratinjau langsung (StartAllBack mengelompokkan Desktop/Start/Search/Taskbar). Q21.
- [ ] [BAND-034] P1 | belum | Opsi auto-hide tiga mode + jeda + animasi (YASB `auto_hide` never/always/maximized; Seelen never/always/on-overlap; macOS). Q19.
- [ ] [BAND-035] P2 | belum | `reserve_space` dock opsional (Command Palette Dock memakai AppBar; Mashell dock mengambang tanpa appbar sesuai ARCHITECTURE).
- [ ] [BAND-036] P2 | belum | Opsi "sembunyikan bar saat layar penuh" butuh "selalu di atas" (YASB `hide_on_fullscreen`) dan dipisah dari auto-hide.
- [ ] [BAND-037] P2 | belum | Pengaturan "gabungkan ikon": jangan gabung / gabung (ExplorerPatcher) — Mashell D34 selalu gabung per exe; bahas apakah perlu pilihan.
- [ ] [BAND-038] P3 | belum | Format jam kustom dengan opsi detik (ExplorerPatcher, Windhawk jam kustom).
- [ ] [BAND-039] P2 | belum | Mode aman: tahan tombol (Rainmeter: Ctrl) untuk memulai tanpa konfigurasi bermasalah; Mashell sudah punya `--restore-taskbar`, tambah `--safe`.
- [ ] [BAND-040] P2 | ada | Autostart opt-in (D27) dan pembaruan otomatis (D35) — pembanding: Rainmeter auto update; Open-Shell punya pemeriksa update yang bisa dimatikan.

### Kasus tepi
- [ ] [BAND-041] P1 | belum | Layar penuh: bar/dock sembunyi, tidak menimpa game; ketika keluar, kembali ke atas (Command Palette Dock: "always on top kecuali layar penuh"; YASB `hide_on_fullscreen`).
- [ ] [BAND-042] P1 | belum | Restart Explorer: daftarkan ulang appbar dan topmost (Command Palette Dock memulihkan posisi).
- [ ] [BAND-043] P1 | belum | Auto-hide menyerah bila taskbar atau aplikasi lain sudah memakai auto-hide di tepi yang sama (Command Palette Dock).
- [ ] [BAND-044] P2 | belum | Jendela yang disaring: cloaked, tanpa judul/proses, tidak bisa di-minimize (`strictFiltering` YASB). Ada `window_filter`; periksa `canMinimize`.
- [ ] [BAND-045] P2 | belum | Perubahan resolusi/DPI/monitor dipasang/dicabut: bar/dock dibuat ulang (YASB) atau diposisikan ulang.
- [ ] [BAND-046] P2 | belum | Hanya satu instance (YASB: instance kedua tidak melakukan apa-apa dan log menulis alasannya). Cek Mashell `[perlu uji]`.
- [ ] [BAND-047] P2 | belum | Taskbar Windows disembunyikan tanpa mengubah pengaturan pengguna secara permanen (TaskbarX: portabel, tidak mengubah registri, tutup = berhenti; 7+TT: hanya registri sendiri). D26 sudah mensyaratkan pemulihan.

### Aksesibilitas
- [ ] [BAND-048] P2 | belum | Tooltip nama aplikasi saat hover dan untuk ikon bar (taskbar asli, Seelen).
- [ ] [BAND-049] P3 | belum | Ukuran teks dan kontras mengikuti pengaturan Windows (PowerToys Run: ukuran teks; Windows: kontras tinggi) `[perlu uji]`.
- [ ] [BAND-050] P3 | belum | Layar sentuh: auto-hide dimatikan dan target sentuh lebih besar (Seelen v2.7.0).

### Performa/RAM
- [ ] [BAND-051] P1 | ada | Tanpa timer animasi saat idle; Rainmeter Game Mode menghentikan polling saat game layar penuh. Mashell: hentikan timer bar saat layar penuh `[analisis agent]`.
- [ ] [BAND-052] P2 | belum | Thumbnail berkas di launcher bisa menurunkan kecepatan dan stabilitas (peringatan PowerToys Run): jangan buat thumbnail berkas di v1.
- [ ] [BAND-053] P2 | belum | Pratinjau jendela lewat `DwmRegisterThumbnail` (YASB `WindowThumbnail` dan Seelen) — nol salinan bitmap di RAM; catatan YASB: thumbnail digambar Windows di atas scene sehingga elemen lain di area itu tertutup.
- [ ] [BAND-054] P3 | n/a | Instalasi modular (Open-Shell memilih komponen saat instal) — Mashell satu exe.

### Ketahanan
- [ ] [BAND-055] P1 | belum | Jalur keluar darurat dan pemulihan taskbar/ruang kerja saat crash (Seelen guard, D26, D17).
- [ ] [BAND-056] P2 | n/a | X: menyuntik DLL ke Explorer (Windhawk, 7+TT, ExplorerPatcher, Seelen). Alasan: butuh elevasi, rapuh terhadap build Windows (CHANGELOG ExplorerPatcher), melanggar aturan 3 dan 10.
- [ ] [BAND-057] X | n/a | Tiling window manager (Komorebi, GlazeWM) dan sistem widget/marketplace (Zebar, YASB, Seelen). Alasan: di luar lingkup (AGENTS bagian 8).
- [ ] [BAND-058] X | n/a | Gaya akrilik/blur bar dan dock (YASB `backdrop` butuh Windows 11; akrilik perlu API tak terdokumentasi). Alasan: khusus Windows 11 atau tak terdokumentasi.
- [ ] [BAND-059] P2 | belum | Konflik hotkey: Alt+Space adalah menu sistem jendela di Windows; PowerToys Run dan Flow Launcher memakai hotkey yang sama dan bentrok bila terpasang bersamaan. Beri pesan jelas bila `RegisterHotKey` gagal (ada log; belum UI) `[analisis agent]`.
- [ ] [BAND-060] P2 | belum | Hormati peringatan pintasan tak bekerja di jendela elevated (PowerToys Run): dokumentasikan keterbatasan Alt+Space/Win-hotkey saat jendela admin fokus `[perlu uji]`.

