# Launcher — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: Tahap 2, Tahap 4, D20 · kembaran: `ikon-cache-thumbnail.md` (awalan ICON)

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan dari kode atau penalaran, **[perlu uji]** harus dibuktikan di Windows 10 LTSC 21H2, **[belum terverifikasi]** belum dicek ke sumber primer.

## 1. Ringkasan

Launcher sekarang (`src/launcher.rs`, `ui/launcher.slint`) sudah memegang inti: daftar dari shortcut Start Menu, cache, pencarian substring, navigasi panah, menu power, Alt+Space. Celah terbesar: (1) daftar hanya disegarkan saat Mashell mulai, jadi aplikasi yang baru dipasang tidak muncul; (2) aplikasi UWP tanpa `.lnk` tidak terdaftar; (3) peringkat hanya "awalan lalu sisanya", tanpa riwayat pemakaian; (4) tombol "All Apps" hanya hiasan, belum ada pin.

## 2. Temuan

### 2.1 Sumber daftar aplikasi
- Yang dipindai: folder `Programs` milik semua pengguna dan milik pengguna (kedalaman 4), hanya `.lnk`, dibuang yang bernama uninstall/readme, deduplikasi per nama. Dua folder itu sama dengan known folder Programs dan CommonPrograms. [sumber: https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid]
- Ada folder virtual `FOLDERID_AppsFolder` ("Applications", sejak Windows 8). [sumber: halaman yang sama] **[analisis agent]** Mencacahnya lewat Shell API akan ikut membawa aplikasi UWP inbox; lakukan di proses anak. Isi dan kebisingannya di LTSC **[perlu uji]**.
- **[analisis agent]** `.url` dan `.appref-ms` di Start Menu terlewat. Dua shortcut bernama sama di folder berbeda hanya tampil satu.

### 2.2 Pembaruan daftar tanpa polling
- `refresh_caches_if_needed` hanya dipanggil di `main()`. Umur 6 jam tidak berarti apa-apa selama proses hidup.
- `SHChangeNotifyRegister` mengirim pesan ke sebuah HWND saat isi folder berubah; bisa rekursif, `cEntries` harus 1, dan disarankan memakai `SHCNRF_NewDelivery`. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shchangenotifyregister] Perlu satu registrasi per folder.
- Alternatif tanpa HWND: `ReadDirectoryChangesW` di thread yang tidur. **[belum terverifikasi]**
- **[analisis agent]** Installer memicu banyak peristiwa: tahan (debounce) beberapa detik, lalu jalankan `--build-cache` sekali. Jangan jalankan dua proses anak bersamaan.

### 2.3 Pencarian dan peringkat
- Sekarang: `to_lowercase` + `contains`, awalan didahulukan, urutan abjad. Ikon (`Image`) hanya di-clone, murah.
- **[analisis agent]** Urutan yang wajar: awalan nama, awalan kata ("code" menemukan "Visual Studio Code"), inisial ("vsc"), substring; seri dipecah frekuensi pemakaian. Fuzzy penuh belum perlu untuk ratusan entri.

### 2.4 Pin vs All apps
- UI menampilkan judul "Applications" dan kotak "All Apps" tanpa `TouchArea`. **[analisis agent]** Pilihan: hapus kotak itu, atau buat dua tampilan (Pin sebagai awal, All apps abjad). Mengetik selalu mencari di semua aplikasi.

### 2.5 Keyboard, fokus, hotkey
- Ada: Esc, Enter, panah, Backspace. Belum ada: Home, End, PageUp/Down, Tab ke footer, menu konteks. Karakter diketik lewat `FocusScope`, bukan `TextInput`. **[analisis agent]** akibatnya tidak ada tempel, Ctrl+Backspace, dan IME kemungkinan tidak jalan **[perlu uji]**.
- `RegisterHotKey` gagal bila kombinasi sudah didaftarkan pihak lain; `MOD_NOREPEAT` mencegah pengulangan; kombinasi tombol Windows dicadangkan OS. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey] Sekarang kegagalan hanya masuk log.
- **[analisis agent]** Alt+Space secara bawaan membuka menu sistem jendela; hotkey global merebutnya. PowerToys Run memakai kombinasi yang sama **[belum terverifikasi]**. Jadikan bisa diatur.
- `SetForegroundWindow` hanya diizinkan dengan syarat tertentu (mis. proses menerima input terakhir) dan tetap bisa ditolak. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow] Tombol "Apps" di bar dan hotkey perlu diuji terpisah, juga saat jendela elevated di depan **[perlu uji]**.
- Tutup saat hilang fokus memakai timer 250 ms selama terbuka. Idle tetap nol; bisa diganti peristiwa fokus bila mau lebih sigap. **[analisis agent]**

### 2.6 Animasi, DPI, monitor
- Tanpa animasi buka. **[analisis agent]** Menggeser/memudarkan panel 1036×574 dengan software renderer menggambar ulang seluruh panel tiap frame; kalau mau, cukup transisi hover.
- Posisi memakai `SM_CXSCREEN/SM_CYSCREEN`, jadi selalu di tengah monitor utama, bukan monitor tempat kursor.
- Ukuran panel tetap 1036×574 logis. Pada 1366×768 di skala 150% (area logis 911×512) panel tidak muat. **[analisis agent]**
- Tinggi layar penuh dipakai, bukan area kerja; aman selama panel di tengah dan muat.

### 2.7 Cara meluncurkan
- `.lnk` dibuka lewat `ShellExecute` (argumen dan folder kerja ikut shortcut). Kegagalan hanya dicatat, panel tetap ditutup.
- UWP: target `shell:AppsFolder\<AUMID>` **[belum terverifikasi]**. Admin: verb `runas` memunculkan UAC **[belum terverifikasi]**; Mashell sendiri tetap tanpa admin.

### 2.8 Skala daftar
- Semua `AppCell` dibuat oleh `for` di dalam `Flickable`. **[analisis agent]** Untuk ratusan aplikasi, elemen di luar layar tetap ada; ukur waktu buka dan RAM sebelum mengubah.
- `reload()` saat panel terbuka mereset pilihan dan gulir.

## 3. DAFTAR PERIKSA

### Data
- [ ] [LAUN-001] P1 | ada | Daftar dari Start Menu pengguna dan semua pengguna, lewat cache.
- [ ] [LAUN-002] P1 | belum | Perbarui daftar saat folder Start Menu berubah (notifikasi + debounce), tanpa polling.
- [ ] [LAUN-003] P2 | belum | Aplikasi UWP inbox lewat AppsFolder, deduplikasi dengan `.lnk`. [perlu uji]
- [ ] [LAUN-004] P2 | sebagian | Penyaringan sampah (uninstall/readme); tambah help, website, dan daftar sembunyikan milik pengguna.
- [ ] [LAUN-005] P3 | belum | Dukung `.url` dan `.appref-ms`; deduplikasi berdasarkan target, bukan hanya nama.

### Pencarian dan tampilan
- [ ] [LAUN-006] P1 | ada | Ketik untuk menyaring, awalan didahulukan, pilihan kembali ke pertama.
- [ ] [LAUN-007] P2 | belum | Peringkat awalan kata, inisial, lalu substring.
- [ ] [LAUN-008] P2 | belum | Peringkat menurut frekuensi/terakhir dipakai, disimpan lokal dengan tulis atomik.
- [ ] [LAUN-009] P2 | belum | Keadaan "tidak ada hasil".
- [ ] [LAUN-010] P2 | belum | Pin di launcher dan tampilan All apps; sampai itu ada, hapus kotak "All Apps" yang mati.
- [ ] [LAUN-011] P2 | belum | Panel menyesuaikan area kerja (kolom/baris berkurang di layar kecil).
- [ ] [LAUN-012] P3 | belum | Cari berkas, kalkulator, perintah.
- [ ] [LAUN-013] X | n/a | Pencarian web dan saran daring.

### Input, fokus, monitor
- [ ] [LAUN-014] P1 | ada | Alt+Space buka/tutup.
- [ ] [LAUN-015] P1 | sebagian | Fokus langsung ke pencarian saat terbuka; uji dari hotkey, bar, dan saat jendela elevated aktif.
- [ ] [LAUN-016] P1 | ada | Esc, Enter, panah, klik luar menutup.
- [ ] [LAUN-017] P2 | belum | Home, End, PageUp/Down, Tab.
- [ ] [LAUN-018] P2 | belum | Input teks penuh (tempel, Ctrl+Backspace, IME). [perlu uji]
- [ ] [LAUN-019] P2 | belum | Hotkey bisa diatur; beri tahu pengguna bila pendaftaran gagal.
- [ ] [LAUN-020] P3 | belum | Tombol Windows membuka launcher (butuh hook keyboard; risiko, tinjau dulu).
- [ ] [LAUN-021] P2 | belum | Tampil di monitor yang berisi kursor, dengan skala monitor itu. [perlu uji]

### Peluncuran dan lain-lain
- [ ] [LAUN-022] P1 | ada | Buka lewat ShellExecute lalu tutup.
- [ ] [LAUN-023] P2 | belum | Pesan singkat bila gagal membuka.
- [ ] [LAUN-024] P2 | belum | Ctrl+Shift+Enter/klik = jalankan sebagai administrator.
- [ ] [LAUN-025] P2 | belum | Klik kanan: pin ke dock, pin ke launcher, buka lokasi berkas.
- [ ] [LAUN-026] P2 | ada | Menu power dengan konfirmasi restart/matikan, dan tombol Pengaturan.
- [ ] [LAUN-027] P3 | belum | Transisi hover singkat; hormati "kurangi gerak".
- [ ] [LAUN-028] X | n/a | Animasi buka layar penuh dan blur akrilik.

## 4. Sumber (diakses 28 Des 2026)
- https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid
- https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shchangenotifyregister
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow
- Kode: `src/launcher.rs`, `ui/launcher.slint`, `src/win/shortcuts.rs`, `src/win/hotkey.rs`, `src/main.rs`
