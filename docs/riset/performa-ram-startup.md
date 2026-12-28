# Performa, RAM, dan startup — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D6, D16, D18, D20 · awalan PERF

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

RAM sudah sangat baik (Private sekitar 11 MB setelah launcher dipakai, dibanding Seelen sekitar 753 MB menurut ukuran Andra). Yang belum diukur: waktu startup, CPU idle jangka panjang, RAM dengan dock versi 0.1.3, dan kebocoran handle setelah pemakaian lama. Fokus berikutnya mengukur, bukan mengoptimalkan.

## 2. Temuan

### 2.1 Angka yang ada (docs/PROGRESS.md)

- Tahap 1, bar saja: Private 3,40 MB, Working Set 15,20 MB, 226 handle.
- Tahap 2 setelah cache ikon via proses anak: Private 11,10 sampai 11,30 MB, Working Set 26,60 sampai 31,00 MB, 311 handle.
- Sebelum itu (pindai ikon di proses utama): Private 40,10 MB, 425 handle. D20 terbukti efektif.
- Renderer: software 3,8 MB, femtovg 31,8 MB (D16).

### 2.2 Cara membaca angka

- Halaman yang dipakai bersama beberapa proses ikut dihitung di working set tiap proses. [sumber: https://learn.microsoft.com/windows/win32/memory/working-set]
- **[analisis agent]** Karena itu `measure.ps1` benar mengutamakan Private_MB.
- **[belum terverifikasi]** `PrivateMemorySize64` adalah private commit, bukan private working set, sehingga bisa berbeda dari angka di Task Manager.
- **[analisis agent]** Memangkas working set paksa (`SetProcessWorkingSetSize` / `EmptyWorkingSet`) hanya mempercantik angka dan bisa menambah page fault. Jangan dipakai.

### 2.3 CPU saat idle (dari kode)

- Timer berulang: statistik bar 1 detik (`main.rs`), Recycle Bin 10 detik (`dock.rs`), fokus launcher 250 ms (`launcher.rs`, menurut D18 hanya selagi terbuka).
- Dock memakai peristiwa dengan debounce 120 ms. Timer 20-30 ms hanya untuk menunggu HWND/aktivasi.
- Pemeriksa pembaruan: thread tidur 15 detik lalu 24 jam.
- `bar.set_*_text` dipanggil tiap detik. **[analisis agent]** jam hanya berubah tiap menit, tetapi CPU/RAM berubah. Kalau nilai sama, biayanya kemungkinan kecil. **[perlu uji]**

### 2.4 Startup

- Urutan `main.rs`: tukar pembaruan, buat bar, launcher (baca cache), dock, lalu proses anak bila cache basi (6 jam), baru event loop.
- Jadi launcher dan ikonnya dimuat sebelum bar tampil. **[analisis agent]** bila startup terasa lambat, tunda `launcher::init` sampai setelah bar tampil.
- Slint 1.19.0 mencari font sistem di latar sehingga startup lebih cepat. [sumber: https://github.com/slint-ui/slint/blob/master/CHANGELOG.md]
- **[belum terverifikasi]** Waktu startup belum pernah diukur. Cara sederhana: tulis selisih waktu dari awal `main` sampai "appbar terdaftar" ke `mashell.log`.

### 2.5 Build

- Profil rilis sudah hemat: `opt-level = "s"`, LTO, `codegen-units = 1`, `strip`, `panic = "abort"`.
- **[analisis agent]** Tidak perlu allocator khusus atau UPX. UPX juga berisiko memicu antivirus. **[belum terverifikasi]**
- Fitur `accessibility` Slint tidak aktif (tidak ada `accesskit` di `Cargo.lock`). Mengaktifkannya perlu diukur, lihat A11Y.

### 2.6 Usulan pengukuran (satu tabel, sekali per rilis)

- Startup dingin dan hangat (ms).
- Private_MB: baru mulai, setelah 10x launcher, setelah 8 jam.
- Handles: awal dan setelah 8 jam (naik terus = bocor).
- CPU_Sec: selisih selama 10 menit idle.

## 3. Daftar periksa

- [ ] [PERF-001] P1 | ada | Profil rilis dioptimalkan ukuran + LTO
- [ ] [PERF-002] P1 | ada | Pemindaian ikon di proses anak (D20)
- [ ] [PERF-003] P1 | sebagian | Ukur ulang RAM versi 0.1.3 dengan dock aktif
- [ ] [PERF-004] P1 | belum | Ukur CPU idle 10 menit dan handle setelah 8 jam
- [ ] [PERF-005] P2 | belum | Catat waktu startup ke log
- [ ] [PERF-006] P2 | belum | `measure.ps1` mencetak selisih CPU dalam selang waktu
- [ ] [PERF-007] P3 | belum | Tunda inisialisasi launcher bila startup terbukti lambat
- [ ] [PERF-008] P3 | belum | Lewati `set_*_text` bila nilai sama, bila CPU idle terbukti tinggi
- [ ] [PERF-009] X | belum | Memangkas working set paksa

## 4. Sumber

- https://learn.microsoft.com/windows/win32/memory/working-set
- https://github.com/slint-ui/slint/blob/master/CHANGELOG.md
- `docs/PROGRESS.md`, `docs/DECISIONS.md` (D16, D18, D20)
- Kode proyek: `Cargo.toml`, `src/main.rs`, `src/dock.rs`, `src/launcher.rs`, `scripts/measure.ps1`
