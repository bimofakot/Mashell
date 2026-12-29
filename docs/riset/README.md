# docs/riset — Indeks bahan riset

> **DIABAIKAN DULU (keputusan Andra, 29 Des 2026).** Jangan baca folder ini kecuali Andra memintanya: terlalu boros limit dan
> membuat pengerjaan tidak maju. Rujukan fitur yang dipakai sekarang: `../RISET-FITUR.md` (bagian yang relevan saja).
> Riset lanjutan (bagian "Belum diriset" dan "Kurang dalam") hanya satu file per sesi, dan setelah Andra memberi izin.

Bahan riset, BUKAN keputusan (keputusan tetap di `../DECISIONS.md`). Disusun 27-28 Des 2026. Belum diperiksa ulang silang dan belum ada yang diuji di Windows.

## Cara pakai
Sebelum mengerjakan fitur: buka file fiturnya, baca daftar periksanya, pilih butir yang masuk potongan itu, dan centang `[x]` setelah lulus uji.
Prioritas: P1 standar, P2 umum, P3 pemanis, X sengaja tidak dikerjakan. Kolom status (ada/sebagian/belum) adalah hasil baca kode saat riset.
Penanda `[perlu uji]` dan `[belum terverifikasi]` belum boleh dianggap fakta.

## File
| File | Awalan | Isi |
|---|---|---|
| dock.md | DOCK | Dock |
| dock-pratinjau-thumbnail.md | THUMB | Pratinjau jendela saat hover |
| dock-menu-jumplist-lencana.md | MENU | Menu klik kanan, jump list, lencana |
| launcher.md | LAUN | Launcher |
| ikon-cache-thumbnail.md | ICON | Ikon dan cache |
| bar-atas.md | BAR | Bar atas |
| kontrol-sistem.md | SYS | Volume, jaringan, baterai, dll |
| slint-rendering-windows.md | SLINT | Slint di Windows |
| animasi.md | ANIM | Animasi |
| performa-ram-startup.md | PERF | RAM dan waktu mulai |
| tema-aksesibilitas-bahasa.md | A11Y | Tema, aksesibilitas, bahasa |
| seelen-ui.md | SEELEN | Seelen UI |
| perbandingan-shell-lain.md | BAND | Shell dan dock lain |

Rujukan fitur yang aktif dipakai (temuan uji 0.1.3): `../RISET-FITUR.md`.

## Belum diriset
- [ ] ketahanan-shell.md (RESI): sembunyikan taskbar, restart Explorer, DPI/monitor, sleep, satu instans, mode aman
- [ ] pengaturan-config.md (CONF): skema config, jendela Pengaturan, tabel kunci dan nilai bawaan
- [ ] autostart-installer-pembaruan.md (DIST): autostart, Inno Setup, tanda tangan kode, pembaruan aman
- [ ] keamanan-diagnostik.md (DIAG): log, crash dump, rantai pasokan, privasi
- [ ] musik-media.md (MEDIA)
- [ ] tray-sistem.md (TRAY)
- [ ] notifikasi.md (NOTIF)

## Kurang dalam (perlu diperdalam)
File yang dibuat dengan batas ringkas: animasi, performa, slint, tema/aksesibilitas, launcher, ikon/cache, bar atas, kontrol sistem, pratinjau dock, menu dock.
