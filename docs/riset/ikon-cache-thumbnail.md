# Ikon, Cache, dan Thumbnail — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D20, D34 · kembaran: `launcher.md` (awalan LAUN), `dock.md` (DOCK)

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan dari kode atau penalaran, **[perlu uji]** harus dibuktikan di Windows 10 LTSC 21H2, **[belum terverifikasi]** belum dicek ke sumber primer.

## 1. Ringkasan

Fondasinya sehat: ikon diambil proses anak (RAM turun dari 40,10 MB ke sekitar 11 MB private menurut `docs/PROGRESS.md`), disimpan sebagai cache biner `LSAC1`, ditulis lewat berkas sementara. Yang perlu dibenahi: kemungkinan alfa salah pada jalur cadangan, ukuran tunggal 64 px, cache tidak tahu kapan sumbernya berubah, dan tidak ada ikon cadangan bergambar.

## 2. Temuan

### 2.1 Pengambilan ikon
- Cara 1 `IShellItemImageFactory::GetImage` (`ICONONLY | BIGGERSIZEOK`), cara 2 daftar gambar sistem extra-large (48 px).
- Ekstraksi bisa lama dan tidak boleh di thread UI; di thread UI hanya `MEMORYONLY`/`INCACHEONLY`. `HBITMAP` wajib dihapus pemanggil. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage] Kode sudah sesuai.
- `BIGGERSIZEOK` berarti pemanggil yang menskalakan bila gambar lebih besar. [sumber: halaman yang sama] `bitmap_bgra` menerima ukuran apa adanya, jadi entri bisa lebih besar dari 64 px. **[analisis agent]**
- COM diinisialisasi MTA. **[belum terverifikasi]** sebagian ekstensi shell mengharapkan STA; cek bila ada ikon kosong di log.
- **[analisis agent]** Satu ekstensi shell yang menggantung menahan seluruh proses anak; `child.wait()` tanpa batas waktu.

### 2.2 Ukuran dan DPI
- Launcher menampilkan 56 px logis: 64 px cukup di 100%, diperbesar di 125% (70 px) ke atas. Jalur cadangan 48 px sudah diperbesar di 100%. **[analisis agent]**
- Panduan ikon Microsoft (ditulis untuk Windows 11) memakai target 24 px di taskbar pada 100%, 48 px pada 200%. [sumber: https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-construction] Dipakai hanya sebagai patokan.
- **[analisis agent]** Usul: simpan 96 px (36 KB per ikon) atau ukuran mengikuti skala terbesar; hitung dampak RAM dulu.

### 2.3 Alfa
- Cache dimuat dengan `from_rgba8_premultiplied`. `finish_rgba` hanya menukar B/R, tidak mengalikan alfa.
- Halaman `GetImage` tidak menyebut format alfa. **[belum terverifikasi]** hasil factory umumnya premultiplied, sedangkan bitmap warna dari `GetIconInfo` umumnya alfa lurus. Bila benar, ikon jalur cadangan akan berpinggiran terang. **[perlu uji]** dengan ikon semi-transparan.
- Ikon tanpa alfa: piksel hitam murni dijadikan transparan, bagian hitam ikon lama bisa berlubang. `hbmMask` tidak dipakai. **[analisis agent]**
- Ikon yang seluruhnya hitam dianggap kosong (`any_color` hanya melihat RGB).

### 2.4 Ikon UWP
- Aset paket punya varian `targetsize-*` dan `altform-unplated`; tanpa unplated, ikon tampil kecil di atas pelat. [sumber: halaman app-icon-construction]
- **[analisis agent]** Cukup minta ikon lewat item `shell:AppsFolder\<AUMID>` dengan factory yang sama, tanpa membaca manifest sendiri. Pelat dan warna latarnya **[perlu uji]**.

### 2.5 Cache biner
- Format: magic `LSAC1`, jumlah, lalu nama, path, lebar, tinggi, RGBA. Versi ada di magic; magic beda = daftar kosong.
- Parser aman: semua pembacaan dibatasi panjang data, perkalian diperiksa, rusak = kosong. **[analisis agent]**
- Daftar kosong tidak memaksa bangun ulang: `is_stale` hanya melihat mtime. Cache rusak atau berformat lama yang masih baru membuat launcher kosong sampai 6 jam. Perlu cek magic.
- Tulis: berkas `.tmp` lalu `rename`. `MoveFileExW` dengan `REPLACE_EXISTING` mengganti berkas tujuan; `WRITE_THROUGH` menunda kembali sampai pindah tercatat di disk. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw] **[belum terverifikasi]** `std::fs::rename` memakai penggantian semacam itu di Windows. Tanpa flush isi berkas, mati listrik bisa menyisakan berkas rusak (tertangani oleh parser bila cek magic ditambahkan).
- **[analisis agent]** Nama `.tmp` tetap: dua proses `--build-cache` bersamaan bisa saling menimpa. Pakai PID di nama.
- `put_str` memotong di 65535 byte, praktis tak tercapai.

### 2.6 Basi dan pembaruan
- Pemicu sekarang: umur > 6 jam atau pin berubah, hanya saat mulai.
- **[analisis agent]** Lebih tepat: notifikasi folder (LAUN-002) untuk daftar, ditambah sidik jari per entri (path, mtime, ukuran) agar hanya ikon yang berubah diekstrak ulang. Aplikasi yang diperbarui di tempat tanpa mengubah `.lnk` tetap butuh penyegaran berkala saat mulai.

### 2.7 RAM
- 64×64×4 = 16 KB per ikon; 200 aplikasi sekitar 3,2 MB, ditahan di `AppEntry`. File dibaca utuh lalu disalin dua kali saat muat (puncak sesaat sekitar tiga kali). Launcher dan dock masing-masing membaca cache. **[analisis agent]**
- Jangan memuat ikon hanya saat panel terbuka sebelum ada ukuran yang menunjukkan perlu.

### 2.8 Thumbnail berkas
- Mashell belum menampilkan berkas, jadi belum dibutuhkan.
- Shell memuat `IThumbnailProvider` di luar proses untuk isolasi bila lewat jalur `IThumbnailCache`. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/thumbcache/nn-thumbcache-ithumbnailprovider] **[analisis agent]** Bila kelak perlu: pakai factory dengan `THUMBNAILONLY` di proses anak atau thread latar, mengandalkan cache thumbnail Windows, tanpa cache sendiri.

## 3. DAFTAR PERIKSA

### Pengambilan
- [ ] [ICON-001] P1 | ada | Ekstraksi di proses anak, bukan proses utama.
- [ ] [ICON-002] P1 | ada | Factory shell dengan cadangan daftar gambar sistem; handle GDI dibebaskan.
- [ ] [ICON-003] P1 | sebagian | Ikon cadangan: sekarang kosong di launcher (huruf awal di dock); tambah gambar generik di launcher.
- [ ] [ICON-004] P2 | belum | Batas waktu proses anak agar tidak menggantung selamanya.
- [ ] [ICON-005] P2 | belum | Ikon UWP lewat AppsFolder. [perlu uji]

### Kualitas
- [ ] [ICON-006] P1 | sebagian | Alfa benar di kedua jalur (premultiply pada jalur HICON bila uji membenarkan). [perlu uji]
- [ ] [ICON-007] P2 | sebagian | Ikon lama tanpa alfa memakai `hbmMask`.
- [ ] [ICON-008] P2 | belum | Ukuran ikon cukup untuk 150–200%; skalakan turun bila sumber terlalu besar.
- [ ] [ICON-009] P3 | belum | Ambil ulang saat DPI berubah.

### Cache
- [ ] [ICON-010] P1 | ada | Cache biner berversi (magic), pembacaan tahan data rusak.
- [ ] [ICON-011] P1 | belum | Bangun ulang bila magic salah atau berkas rusak, bukan hanya bila tua.
- [ ] [ICON-012] P2 | sebagian | Tulis atomik; tambah nama sementara unik dan flush sebelum ganti nama.
- [ ] [ICON-013] P1 | belum | Segarkan saat aplikasi dipasang/dihapus tanpa mulai ulang (lihat LAUN-002).
- [ ] [ICON-014] P2 | belum | Sidik jari per entri agar ekstraksi hanya untuk yang berubah.
- [ ] [ICON-015] P2 | belum | Catat ukuran ikon yang diminta di header; naikkan magic saat format berubah.
- [ ] [ICON-016] X | n/a | Kompresi PNG atau basis data untuk cache: menambah dependensi, manfaat kecil.

### RAM dan thumbnail
- [ ] [ICON-017] P2 | belum | Ukur dengan `measure.ps1` setelah ukuran ikon dinaikkan.
- [ ] [ICON-018] P3 | belum | Berbagi buffer gambar antara launcher dan dock.
- [ ] [ICON-019] P3 | belum | Thumbnail berkas, hanya bila ada fitur yang menampilkan berkas.
- [ ] [ICON-020] X | n/a | Memuat handler thumbnail langsung di proses utama.

## 4. Sumber (diakses 28 Des 2026)
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage
- https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-construction
- https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw
- https://learn.microsoft.com/en-us/windows/win32/api/thumbcache/nn-thumbcache-ithumbnailprovider
- Kode: `src/appcache.rs`, `src/win/shortcuts.rs`, `src/main.rs`; angka RAM dari `docs/PROGRESS.md`
