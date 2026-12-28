# Animasi — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D16, UI-SPEC "Catatan perilaku", ROADMAP (animasi halus yang murah) · awalan ANIM

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak ada sumber primer.

## 1. Ringkasan

Belum ada satu pun `animate` di `ui/*.slint`. Animasi murah cukup memakai `animate` bawaan Slint pada warna, opasitas, dan posisi kecil, dengan durasi pendek dan tanpa animasi berulang. Sejak 1.19.0 Slint sudah mengikuti setelan "kurangi gerak" Windows.

## 2. Temuan

### 2.1 Mekanisme Slint

- `animate <properti> { duration: ...; }` memutar animasi setiap kali nilai properti berubah, baik dari binding, state, maupun logika. [sumber: https://docs.slint.dev/latest/docs/slint/guide/language/coding/animation/]
- Parameter: `delay`, `duration`, `iteration-count`, `easing`, `direction`, `enabled`. Satu blok bisa mencakup beberapa properti (`animate x, y`). [sumber: halaman yang sama]
- State dan transisi dibahas di halaman terpisah. [sumber: halaman yang sama]
- 1.19.0: animasi mengikuti setelan kurangi gerak sistem di Windows. [sumber: https://github.com/slint-ui/slint/blob/master/CHANGELOG.md]
- 1.19.0: jendela Windows tidak lagi digambar terus ketika jendela lain beranimasi (#13795). [sumber: changelog di atas] **[analisis agent]** relevan karena Mashell punya tiga jendela dalam satu proses (D6).
- Ada easing `spring` di rilis terdahulu. [sumber: changelog di atas] Tidak diperlukan.

### 2.2 Setelan Windows

- `SPI_GETCLIENTAREAANIMATION` menyatakan apakah pengguna ingin animasi UI dimatikan. [sumber: https://learn.microsoft.com/en-gb/windows/win32/winauto/client-area-animation]
- **[perlu uji]** Matikan "Tampilkan animasi di Windows", lalu pastikan animasi Mashell ikut hilang tanpa mulai ulang. Bila Slint sudah cukup, jangan tambah kode Win32 sendiri.

### 2.3 Biaya

- **[analisis agent]** Renderer software menggambar di CPU. Biaya naik dengan luas area yang berubah dan lamanya animasi. Sorotan hover 44x56 px murah, memudarkan panel launcher 1036x574 px jauh lebih mahal.
- **[analisis agent]** `iteration-count` tak terbatas (spinner, denyut) membuat CPU tidak pernah idle. Bertentangan dengan UI-SPEC.
- **[belum terverifikasi]** Angka CPU animasi renderer software di perangkat uji. Ukur dengan `scripts/measure.ps1` (kolom CPU_Sec sebelum dan sesudah 20 kali hover).

### 2.4 Usulan isi (kecil saja)

- Hover sel dock, pil bar, sel launcher: `animate background { duration: 100ms; }`.
- Titik aktif dock: transisi warna 120ms.
- Buka launcher: tanpa animasi dulu. **[analisis agent]** jendelanya di-show/hide (D18), memudarkan seluruh jendela butuh repaint besar.
- Auto-hide dock (Q19): geser posisi 120-160ms. **[perlu uji]** apakah memindah jendela tiap frame terasa halus, karena itu di luar `animate` isi jendela.
- Durasi di bawah 200ms. **[analisis agent]** pedoman praktis, bukan standar.

### 2.5 Yang dihindari

- Perbesaran ikon gaya macOS dengan transform: renderer software belum mendukung skala. [sumber: https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/]
- Timer animasi buatan sendiri di Rust.

## 3. Daftar periksa

- [ ] [ANIM-001] P1 | ada | Tidak ada animasi yang berjalan saat idle
- [ ] [ANIM-002] P2 | belum | Transisi warna hover di dock, bar, launcher (maks 150ms)
- [ ] [ANIM-003] P2 | sebagian | Mengikuti "kurangi gerak" Windows (bawaan Slint 1.19, perlu uji)
- [ ] [ANIM-004] P2 | belum | Ukur CPU dan Private_MB sebelum/sesudah animasi ditambahkan
- [ ] [ANIM-005] P3 | belum | Transisi titik aktif/berjalan di dock
- [ ] [ANIM-006] P3 | belum | Geser halus auto-hide dock (menunggu Q19)
- [ ] [ANIM-007] X | belum | Perbesaran ikon gaya macOS
- [ ] [ANIM-008] X | belum | Animasi berulang (denyut, spinner permanen)

## 4. Sumber

- https://docs.slint.dev/latest/docs/slint/guide/language/coding/animation/
- https://github.com/slint-ui/slint/blob/master/CHANGELOG.md
- https://learn.microsoft.com/en-gb/windows/win32/winauto/client-area-animation
- https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/
- Kode proyek: `ui/*.slint`, `docs/UI-SPEC.md`
