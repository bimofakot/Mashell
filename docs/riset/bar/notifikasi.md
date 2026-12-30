# Notifikasi & Flyout Topbar — Riset Mashell

Dibuat 30 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D51, Q15, Tahap 4

## 1. Ringkasan

Sesuai D51, Mashell tidak bergantung penuh pada flyout Windows (`ms-actioncenter:`, `ms-availablenetworks:`), melainkan menyediakan **flyout ringan buatan sendiri** di bawah pil kanan topbar (suara, Wi-Fi, notifikasi, pengaturan cepat) dengan tetap mempertahankan akses cepat ke Settings Windows bila perlu. Di Windows 10 LTSC (build 19044), daftar notifikasi toast aplikasi dapat dibaca secara resmi tanpa admin lewat WinRT `UserNotificationListener` (`Windows.UI.Notifications.Management`).

## 2. Peta perilaku standar

- `P1` **Flyout Suara:** slider volume master (`0..=100%`), tombol mute/unmute, dan tombol pintas *Pengaturan Suara* (`ms-settings:sound`).
- `P1` **Flyout Wi-Fi:** nama SSID aktif, kekuatan sinyal (`0..=100%`), status terhubung/putus, tombol *Jaringan & Internet* (`ms-availablenetworks:`).
- `P1` **Flyout Notifikasi:** daftar notifikasi terbaru (nama aplikasi, judul, isi singkat, waktu), tombol hapus satu / bersihkan semua, dan lencana jumlah notifikasi belum dibaca di ikon lonceng.
- `P2` **Pengaturan cepat ringan:** toggle Do Not Disturb / Focus Assist (bila API tersedia) atau pintasan cepat (Wi-Fi, Bluetooth, Pengaturan Mashell).
- `P1` **Klik di luar flyout / `Esc`:** langsung menutup (hide) flyout.

## 3. API, jebakan & catatan teknis (Windows 10 LTSC)

- **Suara (COM):** `IMMDeviceEnumerator` → `GetDefaultAudioEndpoint(eRender, eConsole)` → `IAudioEndpointVolume::SetMasterVolumeLevelScalar` & `SetMute` (sudah dipakai untuk membaca di v0.1.9; tinggal tambah setter dan daftar `IAudioEndpointVolumeCallback` bila ingin sinkron real-time).
- **Wi-Fi (WLAN API):** `WlanOpenHandle` + `WlanQueryInterface` (`wlan_intf_opcode_current_connection`) sudah ada; bisa ditambah `WlanGetAvailableNetworkList` untuk menampilkan daftar SSID di sekitar.
- **Notifikasi (`UserNotificationListener`):**
  - Ada di Windows 10 1607+ (build 14393+), jadi **didukung penuh di Win10 LTSC 21H2 (19044)**.
  - Wajib cek `UserNotificationListener::Current()?.RequestAccessAsync()` → pengguna harus memberi izin *Notifications* di Windows Settings bila ditolak (`UserNotificationListenerAccessStatus::Denied`).
  - Bila akses belum diizinkan atau tidak tersedia pada skenario non-packaged EXE, sediakan fallback UI yang jelas ("Aktifkan izin notifikasi" + tombol buka `ms-settings:privacy-notifications`) daripada menampilkan kosong tanpa keterangan.
- **Hemat RAM:** gunakan satu jendela Slint *lazy* + `hide()` bersama untuk flyout (berganti konten menurut tombol yang diklik: suara / wifi / notif), bukan 3 jendela terpisah.
