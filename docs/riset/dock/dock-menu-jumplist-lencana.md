# Dock: menu, jump list, lencana — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D20, D34, D36, Q17 · kembaran: `dock.md` (DOCK), `dock-pratinjau-thumbnail.md` (THUMB)

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

Saran: menu klik kanan memakai HMENU native (`TrackPopupMenuEx`), bukan `PopupWindow` Slint: tidak terikat ukuran jendela dock, keyboard dan penutupan ditangani Windows, hampir tanpa RAM. Harga: tampilan mengikuti Windows, bukan tema Mashell. Jump list hanya bisa dibaca sebagian (Recent/Frequent). Lencana dan progress milik aplikasi lain tidak bisa diterima lewat API publik.

## 2. Peta perilaku

### 2.1 HMENU vs PopupWindow

- `PopupWindow` Slint punya `close-policy` (klik mana saja, klik di luar, atau manual). Dokumentasinya tidak menyebut apakah ia jendela terpisah atau dipotong jendela induk. [sumber: https://docs.slint.dev/latest/docs/slint/reference/window/popupwindow/] Untuk dock yang pendek, risiko terpotong: [perlu uji]. Klik di luar jendela no-activate juga belum tentu terdeteksi. [analisis agent, perlu uji]
- HMENU: jendela pemilik harus jadi foreground sebelum `TrackPopupMenu`, kalau tidak menu tidak hilang saat klik di luar; sesudahnya kirim `PostMessage(hwnd, WM_NULL)`. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-trackpopupmenu]
- `TPM_RETURNCMD` mengembalikan ID pilihan (0 = batal), cocok untuk kode Rust tanpa rute `WM_COMMAND`. [sumber: halaman yang sama]
- **[analisis agent]** `TrackPopupMenu` menjalankan loop pesan modal: jangan panggil sambil memegang `borrow_mut` state; hook jendela dan timer tetap bisa masuk. Panggil dari callback yang sudah melepas pinjaman atau lewat antrean event loop. [perlu uji]
- **[analisis agent]** pemilik: jendela dock sendiri atau jendela tersembunyi bersama (DOCK-070). Dock `WS_EX_NOACTIVATE`, jadi `SetForegroundWindow` perlu diuji. [perlu uji]
- Menu gelap untuk HMENU di Windows 10 tidak punya API publik. [belum terverifikasi] Terima tampilan terang.

### 2.2 Isi standar

Urutan usul [analisis agent], meniru taskbar:

- (opsional) daftar Recent jump list
- daftar jendela bila lebih dari satu
- nama aplikasi (buka instance baru)
- Jalankan sebagai administrator (`ShellExecuteW` verb `runas`)
- Buka lokasi berkas
- Sematkan / Lepas dari dock (perlu Q17; hormati `PreventPinning`, lihat DOCK 2.3)
- Tutup jendela / Tutup semua

"Tutup" memakai `PostMessage(WM_CLOSE)` agar aplikasi bisa bertanya simpan. "Tutup paksa" (`TerminateProcess`) hanya untuk jendela hung dan gagal pada proses elevated. [analisis agent]

### 2.3 Fokus dan keyboard

- Dalam HMENU: panah, Enter, Esc, dan mnemonic `&` bawaan Windows. [belum terverifikasi, pengetahuan umum]
- Setelah menu ditutup, kembalikan foreground ke jendela sebelumnya bila tidak ada aksi aktivasi. [analisis agent, perlu uji]
- Membuka menu lewat keyboard bergantung pada DOCK-029.
- Posisi: `TPM_BOTTOMALIGN | TPM_CENTERALIGN` di tepi atas pil. [analisis agent]

### 2.4 Jump list

- `IApplicationDocumentLists` mengambil hanya daftar otomatis **Recent** atau **Frequent**; item yang di-pin pengguna, kategori kustom, dan Tasks tidak bisa dibaca. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-iapplicationdocumentlists]
- `SetAppID` opsional dan menentukan aplikasi yang daftarnya diambil. [sumber: halaman yang sama] Bahwa ini berhasil untuk aplikasi lain: [perlu uji]. Butuh AUMID (Q18); AUMID implisit tidak bisa dibaca (DOCK 2.3).
- `ICustomDestinationList` dipakai aplikasi untuk menyusun daftarnya sendiri, bukan membaca milik orang lain. [belum terverifikasi]
- Mengurai berkas `AutomaticDestinations` / `CustomDestinations`: format tidak didokumentasikan [belum terverifikasi], rapuh; jangan.
- **[analisis agent]** pemanggilan COM shell bisa memuat ekstensi shell (semangat D20): lakukan di proses anak atau ukur dulu.

### 2.5 Lencana dan progress

- Aplikasi memakai `ITaskbarList3` (`SetProgressValue`, `SetProgressState`, `SetOverlayIcon`) setelah menerima pesan `TaskbarButtonCreated`; antarmukanya disediakan Windows, bukan untuk diimplementasikan pihak ketiga. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-itaskbarlist3]
- Tidak ada API publik untuk membaca overlay/progress aplikasi lain. Menerimanya berarti meniru taskbar lewat pesan tak terdokumentasi atau menyuntik Explorer (lihat DOCK bagian 1). [belum terverifikasi untuk detail mekanisme] Di luar lingkup.
- Pengganti yang masuk akal: kedip perhatian (DOCK-004) dan angka dari judul jendela seperti "(3)" sebagai opsi per aplikasi. [analisis agent]
- Lencana UWP (notifikasi): tidak dikerjakan. [analisis agent]

### 2.6 Menu Recycle Bin

- Isi usul: Buka, Kosongkan Recycle Bin (abu-abu bila kosong), Properti.
- `SHEmptyRecycleBinW` dengan path kosong berlaku semua drive; flag `SHERB_NOCONFIRMATION` mematikan konfirmasi. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw] Jangan pakai flag itu: biarkan dialog konfirmasi Windows tampil. [analisis agent]
- Panggilan bisa lama: jalankan di thread lain, lalu perbarui ikon. [analisis agent]
- Properti: `ShellExecuteExW` verb `properties` pada `shell:RecycleBinFolder`. [belum terverifikasi] Boleh ditunda.

## 3. DAFTAR PERIKSA

Format: `- [ ] [KODE-nnn] Prioritas | status-di-kode | deskripsi`.

- [ ] [MENU-001] P1 | belum | HMENU saat klik kanan slot, `TPM_RETURNCMD`, pola foreground + `WM_NULL`.
- [ ] [MENU-002] P1 | belum | Tutup jendela / Tutup semua lewat `WM_CLOSE`.
- [ ] [MENU-003] P1 | belum | Buka instance baru.
- [ ] [MENU-004] P1 | belum | Sematkan / Lepas dari dock (tergantung Q17).
- [ ] [MENU-005] P2 | belum | Daftar jendela di menu bila lebih dari satu.
- [ ] [MENU-006] P2 | belum | Jalankan sebagai administrator.
- [ ] [MENU-007] P2 | belum | Buka lokasi berkas (sembunyikan bila path exe tidak terbaca).
- [ ] [MENU-008] P1 | belum | Recycle Bin: Buka dan Kosongkan (dengan konfirmasi, tidak memblokir UI).
- [ ] [MENU-009] P3 | belum | Recycle Bin: Properti.
- [ ] [MENU-010] P2 | belum | Menu dock kosong: Pengaturan/buka config, Keluar.
- [ ] [MENU-011] P2 | belum | Dock tidak bersembunyi dan tooltip/pratinjau ditutup selama menu terbuka.
- [ ] [MENU-012] P2 | belum | Aman dari reentrancy loop modal.
- [ ] [MENU-013] P3 | belum | Akses keyboard (Menu/Shift+F10).
- [ ] [MENU-014] P3 | belum | Jump list Recent via `IApplicationDocumentLists`, maksimal sekitar 8 item.
- [ ] [MENU-015] P3 | belum | Tutup paksa untuk jendela hung.
- [ ] [MENU-016] P3 | belum | Angka dari judul jendela sebagai lencana opsional.
- [ ] [MENU-017] X | n/a | Overlay/progress aplikasi lain (butuh injeksi atau API tak terdokumentasi).
- [ ] [MENU-018] X | n/a | Tasks/kategori kustom jump list (tidak bisa dibaca API publik).
- [ ] [MENU-019] X | n/a | Menu bertema buatan sendiri selama HMENU cukup.

## 4. Usul pertanyaan untuk Andra

- Tampilan menu bawaan Windows (terang) bisa diterima, atau harus seragam dengan tema Mashell?
- Jump list Recent perlu, atau cukup aksi dasar?
- "Kosongkan Recycle Bin" selalu dengan konfirmasi Windows (usul: ya)?
- Menu dock perlu memuat Keluar Mashell?
- Tutup paksa boleh ada di menu, atau terlalu berisiko?

## 5. Sumber (diakses 28 Des 2026, sebagian salinan tersimpan)

- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-trackpopupmenu
- https://docs.slint.dev/latest/docs/slint/reference/window/popupwindow/
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-iapplicationdocumentlists
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-itaskbarlist3
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw (dikutip dari `dock.md`)
