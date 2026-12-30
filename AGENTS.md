# AGENTS.md — Aturan kerja untuk AI / sesi mana pun

Baca file ini PERTAMA di setiap sesi baru, termasuk saat pindah akun. Bacaan wajib hanya dua: file ini dan
`docs/PROGRESS.md` (posisi terakhir). Dokumen lain dibaca **hanya bila pemicunya terjadi**:

| Dokumen | Baca bila |
|---|---|
| `docs/ROADMAP.md` | mengerjakan sebuah tahap (baca bagian tahap itu saja, misalnya 3b) atau memilih/mengubah urutan tahap |
| `docs/ARCHITECTURE.md` | menambah/memindah modul, file, atau crate, atau mengubah aliran data |
| `docs/DECISIONS.md` | mencatat keputusan baru (cek nomor D terakhir), perubahan berisiko menyalahi keputusan lama (lihat aturan 6), atau ada pertanyaan terbuka yang relevan |
| `docs/UI-SPEC.md` | mengerjakan tampilan; gambar `docs/reference/screenshot-target.webp` (referensi awal saja) **jangan dibuka** tanpa izin Andra dengan tujuan yang jelas |
| `docs/RISET-FITUR.md` | mengerjakan sebuah fitur: baca hanya bagian fitur itu, bukan seluruh file |
| `CHANGELOG.md` | PR yang mengubah perilaku dan saat merilis (aturan 5b): baca bagian `[Belum dirilis]` saja |
| `scripts/measure.ps1` | sebelum menulis angka RAM/CPU (aturan 3, nomor 5) |
| `docs/GITHUB-SETUP.md` | mengatur repo, CI, atau proteksi branch |
| `docs/LOG.md`, `docs/PANDUAN-ANDRA.md` | LOG hanya ditulisi di akhir sesi (tidak perlu dibaca); PANDUAN hanya bila perlu |

Dua aturan pendamping: (1) bila sebuah dokumen menyebut kode atau bagian tertentu (D31, Q18, "3b"), `grep` entri itu saja,
jangan membuka seluruh file; (2) bila ragu sebuah dokumen perlu dibaca atau tidak, `grep` kata kuncinya dulu sebelum membuka.
`docs/HANDOFF.md` dan `scripts/handoff.ps1` sudah tidak ada (serah terima lewat AGENTS.md + PROGRESS.md, D24); rujukan lama di LOG.md dan CHANGELOG.md hanya riwayat.

`docs/riset/` (hasil riset 28 Des 2026) **diabaikan dulu** atas keputusan Andra: jangan dibaca kecuali Andra memintanya,
karena terlalu boros limit. Riset lanjutan hanya satu file per sesi dan setelah Andra memberi izin.

## 1. Proyek dalam satu paragraf

Mashell (nama kerja, boleh diganti) adalah pengganti Seelen UI yang ringan untuk Windows 10: bar atas, launcher aplikasi, dan dock, semuanya ditulis dengan Rust tanpa webview. Tampilan target ada di `docs/reference/screenshot-target.webp` (referensi awal saja). Dikerjakan bersama pemilik proyek (Andra) lewat chat, kodenya dijalankan dan diuji sendiri oleh Andra di PC-nya.

## 2. Lingkungan pemilik

- PC: Asus AIO V222UA, RAM 8 GB, Windows 10 Enterprise LTSC 2021 (21H2), build 19044.7943.
- Repo: https://github.com/bimofakot/Mashell
- LTSC: tidak ada Microsoft Store dan biasanya tidak ada winget. Installer diunduh manual dari halaman Releases GitHub.
- Terminal: PowerShell 7 (`pwsh`). Editor: VS Code.
- Bahasa komunikasi: Indonesia, santai tapi jelas.
- Pembanding RAM: Seelen UI memakai 753,2 MB (627,1 MB di antaranya WebView2). Itu angka yang mau kita kalahkan.

## 3. Aturan keras (jangan dilanggar tanpa persetujuan Andra)

1. Bahasa Rust. Tanpa webview: dilarang Electron, Tauri, WebView2, Chromium, CEF.
2. Toolkit UI: Slint, dengan crate `windows` untuk API sistem. Logika sistem dipisah dari UI supaya toolkit bisa diganti (lihat ARCHITECTURE.md).
3. Jangan mengganti atau mematikan `explorer.exe`. Mashell berjalan berdampingan dengan Explorer sebagai appbar.
4. Satu tahap di ROADMAP harus selesai dan bisa dijalankan sebelum tahap berikutnya dimulai.
5. Jangan menulis angka RAM/CPU sebagai fakta kalau belum diukur. Tulis "target" atau "perkiraan" sampai ada hasil ukur dari `scripts/measure.ps1`.
6. Keputusan di `docs/DECISIONS.md` tidak diubah diam-diam. Kalau perlu berubah, usulkan dulu, tunggu persetujuan, baru catat sebagai keputusan baru.
7. Tambah dependensi baru hanya bila perlu, dan sebut alasannya serta perkiraan dampak ukuran/RAM. Tanya dulu untuk yang besar.
8. Hanya pakai API yang ada di Windows 10 versi LTSC pemilik. Dilarang API khusus Windows 11.
9. Sebelum memakai versi crate atau API tertentu, cek dokumentasi terbarunya. Jangan menulis dari ingatan saja untuk hal yang cepat berubah (Slint, crate `windows`).
10. Tidak boleh butuh hak admin untuk berjalan normal.

## 4. Alur setiap sesi

Awal sesi:
1. Satu jalur kerja, jangan dobel. Project knowledge (sinkronisasi GitHub) tidak dipakai lagi karena boros limit. Ambil file
   yang dibutuhkan lewat `curl` dari `https://raw.githubusercontent.com/bimofakot/Mashell/main/<path>`, satu file per kali,
   dan tampilkan hanya bagian yang perlu (`head`, `grep`, rentang baris). Untuk perubahan docs saja (`.md`), curl sudah
   cukup: unduh file yang diubah, edit, lalu zip dengan path relatif.
   Jangan menjalankan `git clone` kecuali benar-benar dibutuhkan (build, uji kode, atau zip berisi perubahan kode), dan minta
   izin Andra dulu. Bila disetujui, pakai `git clone --depth 1`. Bila sudah ada clone dari sesi yang sama, pakai itu
   (`git fetch origin`, `git reset --hard origin/main`), jangan clone ulang dan jangan membaca file yang sama dari dua tempat.
   Memori chat tidak penting untuk kelangsungan proyek: semua sumber kebenaran ada di repo.
2. Baca file ini dan `docs/PROGRESS.md`; dokumen lain sesuai tabel pemicu di atas. Cek commit terakhir (`git log origin/main`
   bila ada clone; bila tidak, `curl -s "https://api.github.com/repos/bimofakot/Mashell/commits?per_page=5"` dan ambil pesannya
   saja) serta "Prompt sesi berikutnya" di PROGRESS.md supaya tidak mengulang pekerjaan yang sudah selesai atau sudah di-merge.
3. Ringkas ke Andra dalam 3-5 kalimat: tahap sekarang, apa yang sudah jalan, apa tugas berikutnya. Lalu langsung mulai.

Selama sesi:
- Kerja bertahap, kecil, dan bisa diuji. Berikan perintah persis untuk menjalankan dan apa yang harus terlihat.
- Karena akun bisa kena limit kapan saja, selesaikan satu potongan utuh dulu sebelum mulai potongan lain.
- Setiap background task (terminal/proses yang dijalankan di latar belakang) wajib segera dimatikan/dihentikan setelah selesai agar tidak membebani RAM.

Akhir sesi (atau saat curiga hampir kena limit):
1. Perbarui `docs/PROGRESS.md` (status, langkah berikutnya, yang perlu diuji Andra, dan blok "Prompt sesi berikutnya") dan
   `CHANGELOG.md`. Catatan sesi yang panjang masuk ke `docs/LOG.md`, bukan PROGRESS.md.
2. Pastikan kode terakhir bisa di-build, atau tandai jelas di PROGRESS.md kalau tidak.
3. Serahkan hasil sesuai bagian 4a.
4. Tulis "Prompt sesi berikutnya" di akhir balasan terakhir (kotak kode siap salin) dan simpan salinan yang sama di PROGRESS.md.
   Isinya harus spesifik, bukan prompt umum: tugas berikutnya, status branch/PR, hasil uji yang ditunggu, keputusan terbuka,
   dan file kunci. Bila sesi berakhir mendadak, blok di PROGRESS.md yang dipakai, jadi perbarui itu lebih dulu.

### 4a. Cara menyerahkan hasil dan alur git

Ada dua mode kerja:
- **Mode sandbox**: agent bekerja di sandbox (ambil file lewat `curl`, `git clone` hanya bila perlu dan disetujui) dan menyerahkan zip `mashell-<topik>.zip`.
- **Mode workspace lokal**: agent mengedit file langsung di branch baru di workspace lokal (tanpa `curl`, `git clone`, atau zip).

Pada kedua mode, agent TIDAK push ke GitHub tanpa persetujuan Andra. Andra yang menerapkan (di mode sandbox), menguji di Windows, push, dan merge.

Satu PR per versi (sampai versi siap naik) di-merge ke `main` dengan **Create a merge commit** (D49; *Squash and merge* opsional untuk kasus tertentu saja). Spike atau eksperimen kecil cukup di branch sementara untuk diuji lokal dan tidak di-merge ke `main`.

Pengecualian (D31): perubahan yang HANYA menyentuh `.md` atau isi `docs/` boleh langsung di-commit dan di-push ke `main` tanpa branch dan PR
(admin repo ada di bypass list ruleset). Agent memberi zip dan blok PowerShell yang berakhir di `git push origin main`. Perubahan di kode,
`.github/workflows/`, atau `scripts/` tetap lewat PR. Nama branch `tipe/topik-singkat` (mis. `feat/dock-ui`).

Isi serah hasil:
- Zip `mashell-<topik>.zip` (`SendUserFile`) berisi HANYA file yang berubah atau baru, path relatif terhadap akar repo, tanpa
  folder pembungkus, tanpa `target/` dan `.git/`. File yang dihapus ditulis di `_hapus.txt` di akar zip (satu path per baris).
- Blok PowerShell 1 (siap tempel), urutannya: sinkron `main`, buat branch, terapkan zip, cek, `git add`, commit lewat here-string,
  push. Bentuk bakunya:

  ````text
  git switch main; git pull --ff-only
  git switch -c fix/contoh
  pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/apply-zip.ps1
  cargo fmt --check; cargo clippy --all-targets; cargo test
  git add <file satu per satu>
  @"
  fix(bar): ringkasan satu baris

  Badan singkat bila perlu.
  "@ | git commit -F -
  git push -u origin HEAD
  ````

  Tulis uji manual yang harus dilakukan Andra SEBELUM `git push`, sebagai langkah terpisah bila perlu menunggu hasil.
  Untuk uji fungsi/UI harian cukup `cargo run` (profil dev); untuk ukur RAM/CPU (`scripts/measure.ps1`) dan uji akhir sebelum rilis pakai `cargo run --release`. `cargo clean -p mashell` tidak wajib — gunakan hanya saat troubleshooting cache `.slint`/aset.
  Bila zip lebih dari satu, beri nama tiap zip dan tulis `apply-zip.ps1 -Zip "$env:USERPROFILE\Downloads\<nama>.zip"` sesuai urutan eksekusi.
  Kenaikan versi dikerjakan agent sendiri sesuai aturan 5b (Cargo.toml, Cargo.lock lewat `cargo check`, CHANGELOG) di commit terpisah dalam PR.
- Judul dan deskripsi PR (D32): ditulis di chat dalam satu blok teks (```text), mengikuti `.github/pull_request_template.md`
  (Ringkasan, Jenis perubahan, Cara menguji, Daftar periksa). Baris pertama blok = judul PR, sisanya = deskripsi. Tanpa `Set-Clipboard`.
  Bila PR bertambah isinya (mis. perbaikan setelah CI merah), beri blok yang sudah diperbarui, jangan biarkan basi.
- Blok PowerShell 3 (setelah CI hijau dan Andra menekan **Create a merge commit**): bersihkan dan sinkron.

  ````text
  git switch main; git pull --ff-only
  git branch -d fix/contoh
  git fetch --prune
  ````

  Cabang di GitHub terhapus otomatis (pengaturan repo). Pakai `-d` karena merge commit menjaga riwayat; `-D` hanya bila di-squash.
- Di dalam satu PR, commit HARUS dipisah per topik/perubahan secara bersih dan atomik (mis. `feat`, `fix`, `ci`, `docs`, bump versi) agar riwayat di `main` mudah dilacak dan dirawat (D49). Perubahan docs tidak perlu PR terpisah bila satu topik dengan perubahan kode.
- Merge dengan **Create a merge commit** setelah job `CI OK` hijau (*Squash and merge* hanya opsional bila memang perlu).
- Hanya sebut hasil `cargo fmt`, `clippy`, dan `test` yang benar-benar dijalankan. Kode `src/win/*` tidak bisa dibuild di sandbox
  Linux (target Windows tidak bisa dipasang karena jaringan dibatasi), jadi nyatakan terus terang bahwa bagian itu belum
  teruji sampai Andra mencobanya.
- "Selesai" berarti: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` bersih di Linux untuk bagian yang bisa
  dicek, PROGRESS.md dan CHANGELOG.md diperbarui, serta zip, blok PowerShell, dan prompt sesi berikutnya sudah diserahkan.

### 4b. Bila Andra bilang "CI merah" (D38)

Tujuan: langsung ke topik yang sedang dikerjakan, tanpa membaca yang lain. Jangan membuka PR lama yang sudah di-merge, run lama,
log penuh, atau dokumen. Jangan `git clone`.

1. Tentukan PR aktif: nomor atau cabang dari pesan Andra atau dari "Prompt sesi berikutnya". Bila tidak jelas, ambil PR terbuka saja:
   `curl -s "https://api.github.com/repos/bimofakot/Mashell/pulls?state=open&per_page=5"` dan cetak hanya `number`, `title`, `head.ref`,
   `head.sha`. Biasanya satu. Bila lebih dari satu, tanya Andra yang mana.
2. Ambil komentar laporan CI di PR itu, cetak isinya saja (penanda `<!-- mashell-ci-report -->`, pengirim `github-actions[bot]`):
   `curl -s "https://api.github.com/repos/bimofakot/Mashell/issues/<N>/comments?per_page=100"`, lalu saring dengan `python3 -c`.
3. Cocokkan `Commit ujung PR` di komentar dengan `head.sha` PR. Bila beda, laporan usang (push baru atau CI belum selesai): katakan
   itu ke Andra, jangan menebak dari laporan lama.
4. Perbaiki hanya yang disebut laporan, dengan membaca file yang disebut error saja (bukan seluruh repo). Perbaikan berupa commit
   tambahan satu baris di PR yang sama (aturan di atas). Komentar berubah jadi "CI hijau" sendiri setelah lulus.
5. Bila komentar tidak ada (CI gagal sebelum sempat melapor, PR dari fork/Dependabot, atau API menolak karena batas laju tanpa
   token): minta Andra menyalin blok "Salin ke agent" dari ringkasan job di halaman Actions (cara lama).

## 5. Gaya commit

Conventional Commits, bahasa Indonesia, ringkas tapi lengkap. Panjangnya mengikuti besarnya perubahan.

```
tipe(lingkup): ringkasan imperatif, huruf kecil, tanpa titik, maksimal 72 karakter

Badan (dibungkus di 72 karakter), hanya bila perlu: apa yang berubah dan KENAPA, pendekatan
bila ada alternatif, cara menguji, batasan atau hal yang ditunda. Satu paragraf per gagasan.

Refs: #123
BREAKING CHANGE: hanya bila format config atau perilaku lama berubah
```

- Perubahan kecil: subjek saja atau subjek + 1-2 kalimat. Perubahan besar atau berisiko: badan panjang dibolehkan, tapi padat.
- Tipe: `feat`, `fix`, `refactor`, `docs`, `chore`, `perf`, `test`, `ci`, `build`. Lingkup contoh: `bar`, `launcher`, `dock`, `win`, `config`, `build`, `docs`.
- Satu commit satu maksud. Jangan tulis "update" atau "fix bug" tanpa konteks. Tulis tanpa mengandalkan konteks chat.
- Pesan commit (D32, direvisi D49): karena repo memakai **Create a merge commit** (bukan squash merge sebagai bawaan), setiap commit di dalam branch masuk ke riwayat `main` secara utuh. Pisahkan commit sesuai topik/jenis perubahan dengan standar Conventional Commits (subjek imperatif maks 72 karakter + badan singkat bila perlu yang menjelaskan apa dan kenapa). *Squash and merge* hanya opsional untuk kasus tertentu.
- DILARANG ada trailer atribusi alat apa pun (`Co-Authored-By`, link sesi, baris "Generated with") di commit dan deskripsi PR.
  Jangan menyebut nama model atau produk AI; bila perlu merujuk, tulis "agent".

## 5b. Versi, catatan perubahan, dan rilis

- Versi ada di `Cargo.toml` (Semantic Versioning). **Jangan buru-buru menaikkan MINOR (`0.x.0`).** Perbaikan dan penambahan kecil menaikkan PATCH (`0.1.x`). MINOR hanya untuk kemampuan besar yang utuh dan stabil, atau perubahan yang memutus perilaku lama. `1.0.0` bila sudah stabil. Tabel lengkap ada di atas `CHANGELOG.md`.
- Setiap perubahan dicatat di `CHANGELOG.md` (bagian `[Belum dirilis]` dulu). Perbarui bersamaan dengan commit.
- Merilis: naikkan versi di `Cargo.toml` (di dalam PR sebelum di-merge), jalankan `cargo check` agar `Cargo.lock` ikut, pindahkan catatan ke bagian versi baru di `CHANGELOG.md`, commit terpisah di branch, PR, lalu **Create a merge commit** ke `main` (D49). Setelah CI di `main` lulus, workflow `release.yml` membuat tag `vX.Y.Z` dan GitHub Release stabil otomatis dari artefak CI. Jangan membuat tag manual.
- Pindah sesi/akun: lihat `docs/PANDUAN-ANDRA.md` (agent baru cukup membaca `AGENTS.md` dan `docs/PROGRESS.md`).

## 6. Gaya kode

- `cargo fmt` dan `cargo clippy` bersih sebelum commit.
- Semua `unsafe` dan pemanggilan Win32 dibungkus di modul `win/`, dengan komentar singkat kenapa aman. Modul UI tidak boleh memanggil Win32 langsung.
- Tangani error dengan `Result`, jangan `unwrap()` di jalur normal. Log lewat satu mekanisme sederhana ke file di `%LOCALAPPDATA%\Mashell\`.
- Komentar kode dalam bahasa Indonesia atau Inggris, tapi konsisten per file.

## 7. Keselamatan sistem

- Saat keluar normal maupun panic, appbar wajib dilepas (`ABM_REMOVE`), supaya ruang layar tidak "hilang".
- Sediakan cara keluar darurat sejak Tahap 1 (hotkey atau tombol), jangan menunggu belakangan.
- Autostart hanya opt-in dan bisa dimatikan dengan jelas. Dokumentasikan cara mematikannya.
- Jangan mengubah registry atau pengaturan Windows selain yang disetujui di DECISIONS.md.

## 8. Bukan tujuan (jangan dikerjakan kecuali diminta)

Tiling window manager (cukup GlazeWM atau sejenisnya kalau diinginkan), system tray penuh dan notifikasi (ditunda), wallpaper animasi, tema Linux lengkap, dukungan Windows 11.
