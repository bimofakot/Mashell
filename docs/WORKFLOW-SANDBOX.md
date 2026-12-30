# WORKFLOW-SANDBOX.md — Panduan mode sandbox & CI merah

Dokumen ini **hanya dibaca** bila agent berjalan di sandbox (tanpa akses workspace lokal langsung) atau saat Andra bilang **"CI merah"**.

## 1. Mengambil file di mode sandbox

- Jangan memakai project knowledge (sinkronisasi GitHub boros limit).
- Ambil file lewat `curl` dari `https://raw.githubusercontent.com/bimofakot/Mashell/main/<path>`, satu file per kali, dan tampilkan hanya bagian yang perlu (`head`, `grep`, rentang baris).
- Jangan menjalankan `git clone` kecuali benar-benar dibutuhkan (build, uji kode, atau zip berisi perubahan kode), dan **minta izin Andra dulu**. Bila disetujui, pakai `git clone --depth 1`. Bila sudah ada clone dari sesi yang sama, pakai itu (`git fetch origin`, `git reset --hard origin/main`).
- Cek commit terakhir bila tidak ada clone: `curl -s "https://api.github.com/repos/bimofakot/Mashell/commits?per_page=5"`.

## 2. Menyerahkan hasil (mode sandbox)

- Zip `mashell-<topik>.zip` (`SendUserFile`) berisi **hanya file yang berubah atau baru**, path relatif terhadap akar repo, tanpa folder pembungkus, tanpa `target/` dan `.git/`. File yang dihapus ditulis di `_hapus.txt` di akar zip (satu path per baris).
- Blok PowerShell 1 (siap tempel):

  ```powershell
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
  ```

- Bila zip lebih dari satu, beri nama tiap zip dan tulis `apply-zip.ps1 -Zip "$env:USERPROFILE\Downloads\<nama>.zip"` sesuai urutan.
- Kode `src/win/*` tidak bisa dibuild di sandbox Linux; nyatakan terus terang bahwa bagian itu belum teruji sampai Andra mencobanya di Windows.

## 3. Bila Andra bilang "CI merah" (D38)

Tujuan: langsung ke topik yang sedang dikerjakan, tanpa membaca PR lama, run lama, log penuh, atau dokumen. Jangan `git clone`.

1. Tentukan PR aktif: nomor atau cabang dari pesan Andra atau dari `docs/PROGRESS.md`. Bila tidak jelas, ambil PR terbuka saja:
   `curl -s "https://api.github.com/repos/bimofakot/Mashell/pulls?state=open&per_page=5"` dan cetak hanya `number`, `title`, `head.ref`, `head.sha`. Bila lebih dari satu, tanya Andra yang mana.
2. Ambil komentar laporan CI di PR itu (penanda `<!-- mashell-ci-report -->`, pengirim `github-actions[bot]`):
   `curl -s "https://api.github.com/repos/bimofakot/Mashell/issues/<N>/comments?per_page=100"`, lalu saring dengan `python3 -c`.
3. Cocokkan `Commit ujung PR` di komentar dengan `head.sha` PR. Bila beda, laporan usang: beri tahu Andra, jangan menebak dari laporan lama.
4. Perbaiki hanya yang disebut laporan, dengan membaca file yang disebut error saja. Perbaikan berupa commit tambahan di PR yang sama.
5. Bila komentar tidak ada (gagal sebelum sempat melapor, fork/Dependabot, atau batas laju API): minta Andra menyalin blok "Salin ke agent" dari ringkasan job di halaman Actions.
