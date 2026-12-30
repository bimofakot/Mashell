# Widget Musik & Media — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: Tahap 4 (`ROADMAP.md`)

## 1. Ringkasan

Widget musik di dock (atau pil opsional di topbar) menampilkan lagu yang sedang diputar (judul, artis, sampul album) beserta kontrol *Sebelumnya / Putar-Jeda / Berikutnya* untuk Spotify, browser (YouTube/YTM), maupun pemutar lokal. Di Windows 10 1809+ (build 17763+), API resmi tanpa admin dan tanpa hook adalah WinRT **Global System Media Transport Controls** (`Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager`).

## 2. Peta perilaku standar

- `P1` Otomatis mendeteksi sesi media aktif (`GetCurrentSession()`) dan berlangganan event `CurrentSessionChanged`, `PlaybackInfoChanged`, serta `MediaPropertiesChanged` (tanpa polling).
- `P1` Menampilkan judul, artis, status Play/Pause, dan tombol Prev / Play-Pause / Next.
- `P2` Menampilkan sampul album (`Thumbnail` → `IRandomAccessStreamWithContentType` → decode kecil mis. 48×48 px ke `slint::Image`) dengan fallback ikon not musik jika tidak ada thumbnail.
- `P1` Bila tidak ada media yang diputar (`Stopped` / `None`), widget otomatis disembunyikan agar dock/bar tetap ringkas dan tidak memakan RAM.

## 3. API, jebakan & catatan teknis (Windows 10 LTSC)

- **Crate:** fitur `Media_Control` di crate `windows` (`windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager`) — sudah bagian dari ekosistem crate `windows` yang dipakai Mashell, tidak perlu crate berat baru.
- **Jebakan WinRT async di Rust:**
  - `RequestAsync().get()` memblokir thread pemanggil; jalankan di **thread pekerja latar belakang** (bukan thread UI Slint!), lalu kirim hasil ke Slint lewat `slint::invoke_from_event_loop`.
  - Event WinRT (`TypedEventHandler`) dipanggil dari thread MTA; simpan hanya *weak handle* UI atau kirim sinyal via channel/event loop.
- **Hemat RAM:**
  - Jangan simpan bitmap resolusi asli album (sering 640×640 atau 1200×1200 = ~5 MB/gambar di software renderer); resize/downscale ke `48×48` atau `64×64` sebelum dibuat menjadi `slint::Image` dan buang buffer saat sesi berhenti.
  - Decode gambar hanya jika thumbnail berubah (bandingkan judul+artis atau ukuran stream).
