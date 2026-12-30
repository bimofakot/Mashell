# ROADMAP.md

Tanda: [x] selesai dan teruji, [~] kode ada tapi belum diuji, [ ] belum dikerjakan.

Aturan: satu tahap harus lolos "Selesai bila" sebelum lanjut. Anggaran RAM di bawah adalah TARGET, belum terukur. Ukur dengan `scripts/measure.ps1` (utamakan kolom Private_MB) dan catat hasil nyata di PROGRESS.md.

Pembanding: Seelen UI = 753,2 MB. Target total Mashell (bar + launcher + dock): di bawah 80 MB.

## Tahap 0 — Fondasi

- [x] Cek `winver` dan catat hasilnya (Q1).
- [x] Pasang Rust (rustup) dan toolchain build (Q2).
- [x] Buat repo GitHub, taruh isi folder proyek ini, commit pertama.
- [x] `cargo new` dengan Slint, jendela "hello" kecil yang tampil dan bisa ditutup.
- [x] Ukur RAM jendela hello dengan renderer `software` dan `femtovg` (Q3). Catat angkanya di PROGRESS.md.
- [x] Atur profil rilis: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `strip = true`.

Selesai bila: `cargo run --release` menampilkan jendela, angka RAM tercatat, renderer terpilih.

## Tahap 1 — Bar atas

Isi (lihat UI-SPEC.md): tombol "Apps Menu" di kiri, di tengah CPU%, tanggal+jam, RAM terpakai/total, di kanan ikon pintasan (wifi, volume, notifikasi, pengaturan cepat) dan nama user.

- [x] Jendela bar tanpa bingkai, transparan, tidak muncul di taskbar.
- [x] Daftarkan sebagai appbar di tepi atas, jendela lain tidak menutupinya (`SHAppBarMessage`).
- [x] Lepas appbar saat keluar dan saat panic. Hotkey atau tombol keluar darurat.
- [x] Jam, CPU, RAM, nama user, diperbarui lewat timer 1 detik.
- [x] Ikon pintasan membuka panel bawaan Windows (wifi, volume, pusat notifikasi). Cara membukanya diverifikasi dulu di PC Andra.
- [ ] Tangani perubahan resolusi/DPI dan monitor tunggal dulu.
- [x] Tombol "Apps Menu" untuk sementara hanya mencatat log (launcher belum ada).

LULUS UJI 24 Des 2026 (private 3,4 MB). Catatan: klik kedua pada wifi/notifikasi tidak menutup flyout, volume membuka Settings penuh (bukan slider mini). Selesai bila: bar tampil di atas, jendela maksimal tidak menutupnya, keluar dari aplikasi mengembalikan ruang layar, dan pemakaian RAM bar tercatat. Target: di bawah 25 MB.

## Tahap 2 — Launcher

Isi: panel gelap tengah layar, judul "Applications", tombol "All Apps", grid 7 kolom ikon + nama, footer berisi user dan tombol pengaturan, power, layar penuh.

- [x] Pindai shortcut Start Menu (`%ProgramData%` dan `%AppData%`). Versi 1 memakai file `.lnk` apa adanya (dibuka lewat ShellExecute), tanpa `IShellLink`. (lulus uji)
- [x] Ambil ikon lewat `IShellItemImageFactory` + cadangan daftar gambar sistem, dipindai proses anak `--build-cache`, disimpan ke `apps.cache` (format biner sendiri, bukan PNG). Lulus uji putaran 2: 130 aplikasi, tidak ada ikon kosong.
- [x] Grid dengan pilihan memakai keyboard (panah, Enter) dan mouse. Pencarian ketik langsung. (lulus uji)
- [x] Buka lewat hotkey Alt+Space dan tombol "Apps Menu". Tutup dengan Esc atau saat kehilangan fokus. Lulus uji putaran 2.
- [x] Tombol power: kunci, tidur, restart, matikan (restart/matikan minta klik dua kali). (lulus uji)
- [x] Sembunyi vs hancurkan jendela (Q8): memakai hide. Setelah buka-tutup 10 kali Private naik hanya 0,2 MB (11,1 menjadi 11,3 MB), jadi tidak perlu dihancurkan.

Selesai bila: aplikasi bisa dicari dan dibuka dari launcher, ikon muncul benar, buka/tutup terasa cepat. Target total proses: di bawah 50 MB.

LULUS UJI 24 Des 2026 (v0.1.x): Private 11,1 MB idle, 11,2 MB terbuka, 11,3 MB setelah 10 kali buka-tutup.

## Tahap 3 — Dock

Isi: pil gelap di bawah tengah layar, ikon aplikasi yang di-pin, titik penanda aplikasi aktif, Recycle Bin di ujung kanan.

- [x] Daftar pin dari `config.toml` (`src/config.rs`, 6 tes lulus), tampil di dock (potongan 3, menunggu uji Andra).
- [x] (lulus uji `--debug-windows` 26 Des 2026: hook terpasang 4, daftar benar, belum terhubung ke UI) Pantau jendela terbuka lewat `SetWinEventHook` (bukan polling), saring jendela yang pantas tampil (bukan tool window, tidak cloaked).
- [x] Klik: buka aplikasi kalau belum jalan, aktifkan kalau sudah jalan, klik berulang berganti jendela (0.1.3, lulus uji 27 Des 2026, D36). Temuan uji: Tahap 3b.
- [x] Recycle Bin: ikon kosong/isi (`SHQueryRecycleBinW`, ditanya tiap 10 detik), klik membuka folder (0.1.3, lulus uji 27 Des 2026, D36). Realtime: Tahap 3e.
- [~] Pengelompokan per exe dengan penghitung, urutan ikon tetap, ikon pin dari `pins.cache` (D34): dikerjakan di potongan 3 (`dock.slint`, `dock.rs`, `dock_model.rs`), menunggu uji Andra di Windows. Aplikasi non-pin tampil dengan huruf awal (ikon exe di proses utama dilarang D20).
- [ ] Ketahanan dan auto-hide: dipindah ke Tahap 3b sampai 3e di bawah dan dijadikan opsional (D37).

Selesai bila: dock tampil di atas taskbar Windows yang di-auto-hide, penanda aktif akurat saat aplikasi dibuka/ditutup. Target total proses: di bawah 80 MB.

## Tahap 3.5 — Installer dan uninstaller (diprioritaskan sebelum 3b, D39)

Permintaan Andra, 29 Des 2026: installer dan uninstaller dikerjakan SEBELUM Tahap 3b supaya aplikasinya jelas bentuknya, sekaligus merapikan alur pembaruan. Status: **SELESAI dan lulus uji Andra (29 Des 2026, versi 0.1.4)**. Satu butir (atau satu kelompok kecil) satu branch satu PR; perubahan CI dan skrip lewat PR (bukan push langsung ke `main`).

- [x] **Putuskan rancangan dulu** (D40 sampai D42). Runner CI Windows sudah membawa Inno Setup 6.7.1 (dicek 29 Des 2026), jadi tidak perlu diunduh.
- [x] **Installer** (D40): Inno Setup, per-pengguna tanpa admin, opsi autostart (opt-in, D27), pintasan, entri Tambah/Hapus Program. Dikompilasi di job `build` `ci.yml` (Windows); `release.yml` hanya melampirkan Setup.exe + `.sha256` di samping `mashell.exe` (rilis tidak build ulang).
- [x] **Uninstaller**: hentikan proses Mashell yang berjalan, keluar rapi agar appbar dilepas (D43; `--restore-taskbar` menyusul bersama D26), hapus nilai autostart di `HKCU\...\Run`, hapus berkas program, dan hapus entri Tambah/Hapus Program. Data di `%LOCALAPPDATA%\Mashell\` (config, log, cache) sesuai jawaban Q26.
- [x] **Alur pembaruan baru** (D41): cek dan beri tahu saja; versi terpasang lewat Setup senyap setelah konfirmasi, versi portable tukar exe setelah konfirmasi.
- [x] **Merapikan pembaruan**: hapus `mashell.exe.old` setelah versi baru berjalan normal, bersihkan `update\` dan `pending.txt`.
- [x] **Uji di Windows (Andra)**: pasang bersih; pasang ulang di atas versi lama; jalankan pembaruan otomatis dari versi terpasang; uninstall lalu cek tidak ada sisa (proses, nilai `Run`, berkas program, taskbar Windows normal kembali).
- [x] README: panduan pasang dan hapus (menggantikan butir terkait di Tahap 5).

Tahap 3b kini berjalan.

## Tahap 3b sampai 3e — Temuan uji 0.1.3 dan lanjutan dock

Dari uji 0.1.3 di Windows oleh Andra, 27 Des 2026. Riset dan sumber: `docs/RISET-FITUR.md`. Satu butir (atau satu kelompok kecil) satu branch satu PR. Fitur yang memengaruhi perilaku umum bersifat opsional (D37).

### 3b — Perbaikan (versi PATCH)

- [x] **Pin bawaan yang tidak ada**: log menulis `ikon pin kosong` dan `gagal membuka Notepad`. Dugaan kuat: `notepad.exe` tidak ada di PC itu (pencarian PATH, System32, folder Windows gagal), bukan galat kode. Perbaikan: catat kode hasil `ShellExecuteW` dan jalur yang dicari ke log, dan sembunyikan pin bawaan yang tidak ditemukan. Pin dari config pengguna tetap tampil (huruf awal) agar salah ketik terlihat.
- [x] **Klik ulang = minimize**: bila aplikasi punya satu jendela dan jendela itu sedang di depan, klik meminimalkannya (`ShowWindow SW_MINIMIZE`). Logikanya masuk `click_action` (murni, dites di Linux). Aplikasi berjendela banyak tetap berganti melingkar (D36).
- [x] **Pisahkan PWA dari browser**: kunci pengelompokan slot menjadi exe + AppUserModelID jendela (Q18). Selesai di PR #19 (`51f8c22`).

### 3c — Klik kanan dan manajemen pin (satu PR)

- [~] Menu klik kanan pada ikon dock: Pin to dock / Unpin, Buka jendela baru, Tutup jendela. Pin baru dan pelepasan pin tersimpan di `pins.toml` (D45 / Q17, pin dock dan pin launcher dua daftar terpisah).
- [~] Setiap pin bisa dilepas, termasuk pin bawaan. Aplikasi non-pin yang sedang berjalan bisa di-pin dari menunya.
- [x] Pilihan teknis menu: menu popup native Win32 (`CreatePopupMenu` + `TrackPopupMenu`) — 0 MB RAM tambahan saat idle, tidak terpotong batas pil dock 56px.

### 3d — Auto-hide (opsional, Q19 / D47)

- [~] Dock: tiga mode (selalu tampil, sembunyi bila ada jendela yang menutupi dock, auto-hide dari tepi layar). Sudah masuk 0.1.7 (PR #20), tetapi **bug**: masih terlalu agresif, area pemicu meliputi seluruh tepi bawah (seharusnya hanya area dock), dan dock langsung sembunyi saat mouse bergerak memilih ikon.
- [~] Topbar: sembunyi saat aplikasi layar penuh lewat `ABN_FULLSCREENAPP`. Sudah masuk 0.1.7 (PR #20), tetapi **bug**: belum menutup/menyembunyikan topbar saat fullscreen.

### Bug terbuka dari uji 0.1.7 (30 Des 2026)

- [x] **Topbar fullscreen**: topbar disembunyikan saat aplikasi layar penuh (0.1.8, lulus uji lokal).
- [x] **Topbar turun ke bawah setelah kill paksa**: `abd.rc.top = 0` dipaksa sebelum `ABM_SETPOS` (0.1.8).
- [x] **Dock auto-hide area pemicu**: dibatasi hanya pada rentang horizontal pil dock (0.1.8, lulus uji lokal).
- [x] **Dock auto-hide terlalu agresif**: area aktif penuh saat tampil + jeda hysteresis 600 ms sebelum sembunyi (0.1.8, lulus uji lokal).
- [x] **Ikon Wi-Fi tidak akurat**: membaca sinyal aktual lewat `WlanQueryInterface` 0–3 bar (0.1.8, lulus uji lokal).
- [ ] **Menu topbar (suara, notif, pengaturan cepat, Wi-Fi)**: akan dirancang ulang memakai menu/flyout buatan sendiri bersama rencana system tray minimal (D51).

### 3e — Realtime dan ketahanan (opsional, D37)

- [ ] Recycle Bin realtime (Q20): `SHChangeNotifyRegister` ke jendela pesan tersembunyi, polling lambat sebagai cadangan. Status aplikasi berjalan sudah berbasis peristiwa (`SetWinEventHook`, debounce 120 ms), bila Andra melihat tundaan, sertakan contoh dan catat di log.
- [ ] Ketahanan: `TaskbarCreated`, `ABN_POSCHANGED`, naikkan lagi topmost, cek DPI. Aktif hanya bila dinyalakan di `config.toml` (nanti di Pengaturan).

## Tahap 4 — Musik dan polesan

- [ ] Widget musik di dock: judul, sampul, sebelumnya/jeda/berikutnya, lewat API sesi media Windows (`Windows.Media.Control`).
- [ ] Animasi halus yang murah (jangan ada timer animasi saat idle).
- [ ] Tema warna lewat `config.toml`.

Tambahan dari uji 0.1.3 (Andra, 27 Des 2026):

- [ ] Launcher (`Alt+Space`): klik kanan pada aplikasi dengan "Pin to launcher" (daftar terpisah dari pin dock). Tampilan awal hanya aplikasi ter-pin, tombol "All apps" menampilkan seluruh aplikasi terpasang (Q23).
- [ ] Menu profil: nama `andra` di bar dan launcher bisa diklik, memunculkan dropdown pintasan (Q22).
- [ ] Pengaturan Mashell (Q21 / D52): jendela GUI Slint *lazy* + hide untuk kunci opsional D37, autostart (D27), cek pembaruan (D35), pin. Pil "Update X" warna aksennya disesuaikan setelah Q14 final.
- [ ] **Tahap akhir / backlog**: set ikon aplikasi lengkap & fallback sendiri agar tidak ada ikon kosong lintas pengguna (open source).

## Tahap 5 — Pemakaian harian

Permintaan Andra, 26 Des 2026, rancangannya disetujui (D26 sampai D29 di DECISIONS.md):

- [ ] Hapus tombol × di bar setelah semuanya stabil. Keluar tetap lewat Ctrl+Alt+Q (D17), dan sebaiknya ada jalur keluar lain yang jelas.
- [ ] Autostart saat PC menyala, bisa dinyalakan dan dimatikan (D27). Tetap opt-in.
- [ ] Sembunyikan taskbar bawaan Windows sepenuhnya (bukan hanya auto-hide), selalu dipulihkan saat Mashell keluar, panic, atau lewat jalur darurat (D26).
- [~] Pembaruan otomatis (D35, menggantikan D28): cek rilis, unduh, cocokkan SHA-256, tukar saat start berikutnya, pil di bar. Ditulis di 0.1.2, menunggu bukti saat versi berikutnya terbit.
- [ ] Logo dan ikon aplikasi (`.ico` multi-ukuran) yang disematkan ke exe (D29).
- [x] Mashell tidak muncul di taskbar maupun Alt+Tab (tool window), dan tidak membuat ikon di system tray. Sudah berlaku sejak Tahap 1. Pertahankan.
- [ ] Build rilis, file `.exe` tunggal, panduan pasang dan hapus di README.
- [ ] (Dipindah ke Tahap 3.5, D39) Installer dan uninstaller resmi (permintaan Andra, 27 Des 2026): pilih folder pasang, entri Tambah/Hapus Program, uninstaller bawaan. Usul Inno Setup, bawaan per-pengguna agar pembaruan otomatis tetap jalan (Q24). Dibuat di CI (`release.yml`) bersama `.exe` mandiri.
- [ ] Tinjau ulang pemakaian RAM akhir, bandingkan dengan Seelen, catat di PROGRESS.md.

## Ditunda / mungkin nanti

System tray penuh, notifikasi sendiri, multi-monitor, efek blur (akrilik). (Pengaturan lewat GUI kini direncanakan di Tahap 4, Q21.)
