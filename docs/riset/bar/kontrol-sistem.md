# Kontrol sistem — Riset Mashell

Dibuat 28 Des 2026 · status: bahan riset (bukan keputusan) · terkait: D5, D19, D25, D26, D37, Q15

Berkas kembaran: `bar-atas.md` (awalan BAR). Berkas ini berawalan SYS.

Penanda klaim: **[sumber]** ada tautan, **[analisis agent]** kesimpulan agent, **[perlu uji]** harus dibuktikan di Windows 10 LTSC, **[belum terverifikasi]** tidak diperiksa ke sumber.

## 1. Ringkasan

Sekarang bar hanya punya tombol wifi (`ms-availablenetworks:`) dan volume (`ms-settings:sound`), tanpa status apa pun. **[analisis agent]** urutan yang masuk akal: (1) ikon status berbasis peristiwa (volume, jaringan, baterai, layout), (2) panel kecil volume sendiri, (3) sisanya tetap membuka halaman bawaan. Taskbar disembunyikan (D26), jadi indikator yang biasanya ada di sana harus digantikan bar.

## 2. Temuan

### 2.1 Volume

- `IAudioEndpointVolume` (sejak Vista) membaca/mengatur volume dan mute, dan `RegisterControlChangeNotify` mendaftarkan callback perubahan. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume]
- Ganti perangkat bawaan perlu `IMMNotificationClient`, lalu callback didaftarkan ulang. **[belum terverifikasi]**
- Callback datang di thread lain: teruskan ke UI lewat `invoke_from_event_loop` (pola yang sudah ada di `main.rs`). **[analisis agent]**
- Mixer per aplikasi: cukup buka `ms-settings:apps-volume`. [sumber: https://learn.microsoft.com/en-us/windows/uwp/launch-resume/launch-settings-app]

### 2.2 Jaringan

- `NotifyNetworkConnectivityHintChange` butuh minimal Windows 10 2004 (build 19041). [sumber: https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-notifynetworkconnectivityhintchange] **[analisis agent]** 21H2 (19044) memenuhi.
- Kekuatan sinyal dan SSID: Native Wifi (`WlanRegisterNotification`, `WlanQueryInterface`). Di PC tanpa wifi layanan WLAN bisa tidak ada, jadi harus gagal dengan tenang. **[belum terverifikasi]**
- Halaman `ms-settings:network-status` dan `network-wifi` terdokumentasi. [sumber: halaman URI di atas]

### 2.3 Bluetooth

- `BluetoothFindFirstRadio` (sejak Vista) hanya mengenumerasi radio; halamannya tidak menawarkan cara menyalakan/mematikan. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/bluetoothapis/nf-bluetoothapis-bluetoothfindfirstradio]
- Toggle radio ada di WinRT `Windows.Devices.Radios`. **[belum terverifikasi]** untuk aplikasi tanpa paket. Usul: ikon bila ada radio, klik membuka `ms-settings:bluetooth`.

### 2.4 Baterai

- `GUID_BATTERY_PERCENTAGE_REMAINING` (0–100) dan `GUID_ACDC_POWER_SOURCE` memberi peristiwa persen dan sumber daya. [sumber: https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids]
- Daftar lewat `RegisterPowerSettingNotification`, pesan `WM_POWERBROADCAST`; nilai awal dan keberadaan baterai dari `GetSystemPowerStatus`. **[belum terverifikasi]**
- Desktop tanpa baterai: ikon disembunyikan. **[analisis agent]**

### 2.5 Kecerahan

- `SetMonitorBrightness` memakai DDC/CI; banyak monitor tidak patuh penuh, perlu cek `MC_CAPS_BRIGHTNESS`, dan satu panggilan sekitar 50 ms. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-setmonitorbrightness]
- Panel laptop internal biasanya lewat WMI (`WmiMonitorBrightnessMethods`), bukan DDC/CI; hak tanpa admin belum jelas. **[belum terverifikasi]** **[perlu uji]**
- **[analisis agent]** dua jalur plus COM WMI mahal untuk manfaat kecil: tunda, buka `ms-settings:display`.

### 2.6 Layout keyboard

- `GetKeyboardLayout` bersifat per thread; kata rendah hasilnya adalah pengenal bahasa. [sumber: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getkeyboardlayout]
- **[analisis agent]** untuk bar: ambil thread jendela foreground saat fokus berubah (hook WinEvent sudah ada di dock). Ganti layout tanpa pindah fokus tidak tertangkap; `HSHELL_LANGUAGE` pada shell hook kandidatnya. **[perlu uji]**, termasuk jendela konsol dan UWP.
- Tampilkan hanya bila layout terpasang lebih dari satu (`GetKeyboardLayoutList`). **[analisis agent]**

### 2.7 Flyout bawaan vs panel sendiri

| Fitur | Bawaan | Panel sendiri | Usul **[analisis agent]** |
|---|---|---|---|
| Volume | membuka Settings penuh (catatan uji ROADMAP) | slider + mute, murah | sendiri |
| Jaringan | `ms-availablenetworks:` | daftar + sandi, rumit | bawaan |
| Bluetooth | Settings | pairing rumit | bawaan |
| Baterai | Settings | teks persen saja | tooltip + Settings |
| Kecerahan | Settings | dua jalur API | bawaan |
| Layout | Win+Spasi | menu kecil | tampil saja |

- Flyout volume bawaan `SndVol.exe -f` bisa jadi alternatif murah sebelum panel sendiri. **[belum terverifikasi]** **[perlu uji]**

### 2.8 Berbasis peristiwa

- **[analisis agent]** jangan menambah polling ke timer 1 detik; semua status di atas punya callback/pesan. Baca sekali saat start, lalu tunggu peristiwa. Muat COM audio/WLAN hanya sekali dan ukur RAM sesudahnya. **[perlu uji]**

## 3. DAFTAR PERIKSA

Format: `- [ ] [KODE-nnn] Prioritas | status-di-kode | deskripsi`. P1 = standar semua produk, P2 = umum, P3 = pemanis, X = sengaja tidak dikerjakan.

### Volume

- [ ] [SYS-001] P1 | belum | Ikon volume mencerminkan level dan mute, lewat callback.
- [ ] [SYS-002] P1 | belum | Ikuti pergantian perangkat output bawaan.
- [ ] [SYS-003] P2 | belum | Roda mouse di atas ikon mengubah volume; klik tengah = mute.
- [ ] [SYS-004] P2 | belum | Panel slider + mute sendiri (D19 backlog), tutup lewat Esc/klik luar.
- [ ] [SYS-005] P1 | sebagian | Klik membuka kontrol volume (sekarang Settings penuh).

### Jaringan dan Bluetooth

- [ ] [SYS-006] P1 | belum | Ikon status: terhubung, tanpa internet, putus, ethernet vs wifi.
- [ ] [SYS-007] P2 | belum | Kekuatan sinyal dan SSID di tooltip.
- [ ] [SYS-008] P1 | ada | Klik membuka daftar jaringan bawaan.
- [ ] [SYS-009] P2 | belum | Ikon Bluetooth bila ada radio, klik membuka Settings.
- [ ] [SYS-010] P3 | belum | Toggle Bluetooth/wifi langsung. [perlu uji]

### Baterai, kecerahan, keyboard

- [ ] [SYS-011] P1 | belum | Persen dan status isi daya, disembunyikan bila tanpa baterai.
- [ ] [SYS-012] P2 | belum | Penanda baterai lemah.
- [ ] [SYS-013] P3 | belum | Slider kecerahan. [perlu uji]
- [ ] [SYS-014] P2 | belum | Indikator layout (mis. ENG/IND) bila lebih dari satu.
- [ ] [SYS-015] P3 | belum | Klik indikator mengganti layout.

### Perilaku umum

- [ ] [SYS-016] P1 | belum | Semua status berbasis peristiwa, tanpa polling tambahan.
- [ ] [SYS-017] P1 | belum | API/perangkat tidak ada: ikon disembunyikan, dicatat di log, tidak crash.
- [ ] [SYS-018] P2 | belum | Klik kedua menutup flyout/panel. [perlu uji]
- [ ] [SYS-019] P2 | belum | Pengaturan: pilih ikon status yang tampil.
- [ ] [SYS-020] X | n/a | Mengganti OSD volume/kecerahan bawaan.
- [ ] [SYS-021] X | n/a | Daftar wifi dan pairing Bluetooth buatan sendiri.

## 4. Pertanyaan terbuka

- Panel volume sendiri sekarang, atau cukup ikon status dulu?
- PC sasaran laptop atau desktop (menentukan prioritas baterai dan kecerahan)?

## 5. Sumber (diakses 28 Des 2026, sebagian dari salinan tersimpan alat fetch)

- https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume
- https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-notifynetworkconnectivityhintchange
- https://learn.microsoft.com/en-us/windows/win32/api/bluetoothapis/nf-bluetoothapis-bluetoothfindfirstradio
- https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids
- https://learn.microsoft.com/en-us/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-setmonitorbrightness
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getkeyboardlayout
- https://learn.microsoft.com/en-us/windows/uwp/launch-resume/launch-settings-app
