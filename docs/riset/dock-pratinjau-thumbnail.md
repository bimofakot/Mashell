# Dock: pratinjau thumbnail — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D20, D26, D34, Q18 · kembaran: `dock.md` (DOCK), `dock-menu-jumplist-lencana.md` (MENU)

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

Pratinjau hidup bisa dibuat murah dengan DWM thumbnail: DWM yang menggambar isi jendela langsung ke jendela milik kita, jadi tidak ada tangkapan bitmap di proses Mashell. Konsekuensinya: perlu jendela popup terpisah, gambar DWM tidak bisa diatur seperti elemen Slint, dan jendela minimize hanya memberi potret terakhir atau kurang. Saran: tahap awal daftar judul saja, thumbnail menyusul setelah diukur.

## 2. Peta perilaku

### 2.1 API dasar

- `DwmRegisterThumbnail(tujuan, sumber)`: keduanya harus jendela tingkat atas, tujuan harus milik proses pemanggil (atau desktop). Handle hanya berlaku di proses itu, dilepas dengan `DwmUnregisterThumbnail`. [sumber: https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail]
- Tidak ada yang tampil sampai `DwmUpdateThumbnailProperties` dipanggil. Ukuran sumber lewat `DwmQueryThumbnailSourceSize`. Gambar 2D saja. [sumber: https://learn.microsoft.com/en-us/windows/win32/dwm/thumbnail-ovw]
- Properti: `rcDestination`, `rcSource`, `opacity`, `fVisible` (bawaan FALSE), `fSourceClientAreaOnly`. [sumber: https://learn.microsoft.com/en-us/windows/desktop/api/Dwmapi/ns-dwmapi-dwm_thumbnail_properties]
- **[analisis agent]** `rcDestination` memakai piksel koordinat klien jendela tujuan, jadi kalikan faktor skala Slint. [perlu uji]
- **[analisis agent]** thumbnail ditumpuk DWM di atas gambar jendela. Tombol tutup dan judul harus berada di luar persegi thumbnail. [perlu uji]

### 2.2 Jendela tujuan

- **[analisis agent]** jendela dock setinggi pil tidak muat pratinjau, jadi perlu jendela kedua (tool window, no-activate, topmost) di atas ikon.
- Jendela transparan/layered sebagai tujuan bisa bermasalah dengan renderer software. [belum terverifikasi] Mulai dengan latar buram.

### 2.3 Keadaan sumber

- Minimize: jendela tidak punya area klien yang digambar, taskbar hanya menampilkan potret terakhir yang tidak bergerak. [sumber: https://learn.microsoft.com/en-nz/answers/questions/106803/how-to-enable-thumbnail-livepreview-to-be-live-for] Apakah thumbnail yang didaftarkan pihak ketiga selalu mendapat potret itu: [perlu uji]. Siapkan cadangan ikon + judul.
- Jangan restore jendela hanya demi potret: mengganggu pengguna. [analisis agent]
- Cloaked: desktop virtual lain, bagian shell, sebagian UWP. Cek `DWMWA_CLOAKED`. [sumber: https://devblogs.microsoft.com/oldnewthing/20200302-00/?p=103507] Isi thumbnail jendela cloaked: [perlu uji].
- UWP: sumber yang dipakai adalah HWND bingkai (`ApplicationFrameWindow`), bukan `CoreWindow` anak (bukan tingkat atas). [analisis agent, perlu uji] Pengelompokan UWP: lihat DOCK-044.
- Jendela elevated: thumbnail dirender DWM sehingga kemungkinan tetap bisa. [perlu uji]
- Jendela ditutup saat pratinjau terbuka: lepas handle pada peristiwa destroy/hide yang sudah ditangkap hook. [analisis agent]
- Aplikasi bisa memberi bitmap pratinjau sendiri (`DwmSetIconicThumbnail`). [sumber: https://devblogs.microsoft.com/oldnewthing/?p=5153] Apakah ikut tampil pada `DwmRegisterThumbnail`: [belum terverifikasi].

### 2.4 Ukuran, jeda, animasi, penutupan

- Jeda tampil: taskbar Windows memakai `ExtendedUIHoverTime`, bawaan sekitar 400 ms. [sumber komunitas: https://winaero.com/taskbar-thumbnail-hover-delay-windows-10]
- Usul angka [analisis agent]: kotak maksimal 200×120 px logis per jendela, rasio sumber dipertahankan; pindah antar ikon saat sudah terbuka tanpa jeda; tenggang tutup 200–300 ms agar kursor bisa menyeberang ke popup.
- Tutup bila: kursor keluar dock dan popup, klik item, Esc (hanya bila berfokus), aplikasi layar penuh, dock bersembunyi, klik kanan (menu menggantikan).
- Banyak jendela: baris horizontal; bila melebihi lebar layar, kecilkan atau jatuh ke daftar judul. [analisis agent]
- Animasi: jangan animasikan persegi thumbnail per frame; cukup `opacity` singkat atau tanpa animasi. [analisis agent]
- Aero Peek (menampilkan jendela ukuran penuh saat hover thumbnail): tidak ada API publik yang dipakai di sini [belum terverifikasi]; lewati.

### 2.5 Biaya

- DWM menyimpan permukaan jendela sumber; Mashell hanya memegang handle dan jendela popup. **[analisis agent]** biaya utama di proses kita adalah buffer renderer software popup: 800×200 px × 4 byte sekitar 0,64 MB per buffer, pada skala 150% sekitar 1,4 MB. Popup dihancurkan atau disembunyikan sesudah dipakai; ukur dengan `measure.ps1`. [perlu uji]
- Biaya GPU/CPU di dwm.exe muncul hanya selama pratinjau terlihat. [belum terverifikasi]

### 2.6 Rekomendasi bertahap

1. Popup daftar judul (klik untuk aktifkan, tombol tutup). Tanpa DWM.
2. Tambah thumbnail untuk jendela normal; minimize/cloaked jatuh ke ikon + judul.
3. Opsional: tombol tutup, klik tengah tutup, pengaturan jeda dan mati/nyala.

### 2.7 Skenario uji di LTSC 21H2 (semua [perlu uji])

- Jendela biasa: thumbnail hidup dan rasio benar pada 100% dan 150%.
- Jendela minimize sejak sebelum Mashell jalan: potret ada atau jatuh ke cadangan.
- Settings (UWP) normal, minimize, dan suspended.
- Jendela ditutup atau crash saat popup terbuka: tidak ada kotak hantu.
- Buka-tutup popup 100 kali: private MB dan handle tidak tumbuh.

## 3. DAFTAR PERIKSA

Format: `- [ ] [KODE-nnn] Prioritas | status-di-kode | deskripsi`.

- [ ] [THUMB-001] P1 | belum | Daftar jendela (judul) saat hover/klik pada slot berjendela banyak.
- [ ] [THUMB-002] P1 | belum | Klik item mengaktifkan jendela itu (restore lewat `WM_SYSCOMMAND`, lihat DOCK-020).
- [ ] [THUMB-003] P2 | belum | Jendela popup terpisah: tool window, no-activate, topmost, dalam batas layar.
- [ ] [THUMB-004] P2 | belum | Thumbnail DWM: register, set properti, unregister pada setiap jalur penutupan.
- [ ] [THUMB-005] P2 | belum | Jaga rasio dari `DwmQueryThumbnailSourceSize`; kalikan skala DPI.
- [ ] [THUMB-006] P2 | belum | Cadangan ikon + judul untuk minimize, cloaked, ukuran nol, atau HRESULT gagal.
- [ ] [THUMB-007] P2 | belum | Jeda tampil 400 ms, tenggang tutup, tanpa timer yang hidup saat idle.
- [ ] [THUMB-008] P2 | belum | Perbarui atau tutup popup saat jendela sumber lahir/hilang.
- [ ] [THUMB-009] P2 | belum | Tombol tutup per item (`PostMessage(WM_CLOSE)`, tidak memblokir).
- [ ] [THUMB-010] P3 | belum | Klik tengah pada item menutup jendela.
- [ ] [THUMB-011] P3 | belum | Opsi matikan thumbnail dan atur jeda di `config.toml`.
- [ ] [THUMB-012] P3 | belum | Uji khusus UWP (Settings), jendela elevated, multi-DPI.
- [ ] [THUMB-013] P3 | belum | Ukur private MB sebelum, saat, dan sesudah popup.
- [ ] [THUMB-014] X | n/a | Tangkapan sendiri (`PrintWindow`/Windows.Graphics.Capture) untuk pratinjau: boros RAM/CPU.
- [ ] [THUMB-015] X | n/a | Aero Peek ukuran penuh.

## 4. Usul pertanyaan untuk Andra

- Cukup daftar judul, atau perlu thumbnail hidup?
- Popup muncul saat hover, atau hanya saat klik pada slot berjendela banyak (D36 sekarang: klik berputar)?
- Slot dengan satu jendela juga diberi pratinjau, atau cukup tooltip?
- Ukuran thumbnail tetap, atau bisa diatur di `config.toml`?
- Batas RAM tambahan yang masih diterima saat popup terbuka?

## 5. Sumber (diakses 28 Des 2026, sebagian salinan tersimpan)

- https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail
- https://learn.microsoft.com/en-us/windows/win32/dwm/thumbnail-ovw
- https://learn.microsoft.com/en-us/windows/desktop/api/Dwmapi/ns-dwmapi-dwm_thumbnail_properties
- https://devblogs.microsoft.com/oldnewthing/20200302-00/?p=103507
- https://devblogs.microsoft.com/oldnewthing/?p=5153 (hanya dilihat dari hasil pencarian)
- https://learn.microsoft.com/en-nz/answers/questions/106803/how-to-enable-thumbnail-livepreview-to-be-live-for (forum)
- https://winaero.com/taskbar-thumbnail-hover-delay-windows-10 (komunitas, dikutip dari `dock.md`)
