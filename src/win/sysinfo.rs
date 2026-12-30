//! Data sistem untuk bar: CPU, RAM, jam lokal, nama user.

use std::mem::size_of;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::{
    GetLocalTime, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::System::WindowsProgramming::GetUserNameW;
use windows::core::PWSTR;

fn ft(f: FILETIME) -> u64 {
    (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)
}

/// Menghitung persen CPU dari selisih `GetSystemTimes` antar dua pemanggilan.
pub struct CpuSampler {
    prev: Option<(u64, u64, u64)>,
}

impl CpuSampler {
    pub fn new() -> Self {
        Self { prev: None }
    }

    /// Persen pemakaian CPU sejak sampel sebelumnya. `None` pada panggilan pertama.
    pub fn sample(&mut self) -> Option<f32> {
        let (mut idle, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        // SAFETY: tiga pointer menunjuk ke variabel lokal yang hidup selama panggilan.
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };
        let now = (ft(idle), ft(kernel), ft(user));
        let pct = self.prev.map(|(pi, pk, pu)| {
            let idle_d = now.0.saturating_sub(pi);
            // waktu kernel sudah termasuk waktu idle
            let total_d = now.1.saturating_sub(pk) + now.2.saturating_sub(pu);
            if total_d == 0 {
                0.0
            } else {
                (100.0 * (1.0 - idle_d as f64 / total_d as f64)).clamp(0.0, 100.0) as f32
            }
        });
        self.prev = Some(now);
        pct
    }
}

/// (terpakai, total) RAM fisik dalam GB.
pub fn ram_gb() -> Option<(f64, f64)> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `m` valid dan dwLength sudah diisi sesuai ketentuan API.
    unsafe { GlobalMemoryStatusEx(&mut m).ok()? };
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let total = m.ullTotalPhys as f64 / GB;
    let used = (m.ullTotalPhys.saturating_sub(m.ullAvailPhys)) as f64 / GB;
    Some((used, total))
}

#[derive(Default, Clone, Copy)]
pub struct Clock {
    /// 0 = Minggu
    pub day_of_week: u16,
    pub day: u16,
    pub month: u16,
    pub hour: u16,
    pub minute: u16,
}

pub fn local_clock() -> Clock {
    // SAFETY: GetLocalTime tidak punya prasyarat.
    let t = unsafe { GetLocalTime() };
    Clock {
        day_of_week: t.wDayOfWeek,
        day: t.wDay,
        month: t.wMonth,
        hour: t.wHour,
        minute: t.wMinute,
    }
}

pub fn user_name() -> String {
    let mut buf = [0u16; 257];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` cukup besar (UNLEN + 1) dan `len` berisi ukurannya.
    let ok = unsafe { GetUserNameW(Some(PWSTR(buf.as_mut_ptr())), &mut len).is_ok() };
    if ok {
        // `len` sudah termasuk karakter null di akhir.
        let s = String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]);
        if !s.trim().is_empty() {
            return s;
        }
    }
    std::env::var("COMPUTERNAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Pengguna".into())
}

/// Kekuatan sinyal Wi-Fi saat ini dalam 0..=3 bar (0 = putus/tidak ada, 1 = lemah, 2 = sedang, 3 = penuh).
/// Bila gagal membaca atau tidak ada antarmuka Wi-Fi, mengembalikan 0.
pub fn wifi_signal_bars() -> i32 {
    use std::ffi::c_void;
    use windows::Win32::NetworkManagement::WiFi::{
        WLAN_CONNECTION_ATTRIBUTES, WLAN_INTERFACE_INFO_LIST, WLAN_OPCODE_VALUE_TYPE,
        WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanOpenHandle, WlanQueryInterface,
        wlan_interface_state_connected, wlan_intf_opcode_current_connection,
    };

    let mut negotiated: u32 = 0;
    let mut handle = windows::Win32::Foundation::HANDLE::default();
    // SAFETY: parameter output lokal dan valid selama panggilan.
    let rc = unsafe { WlanOpenHandle(2, None, &mut negotiated, &mut handle) };
    if rc != 0 {
        return 0;
    }

    let mut list_ptr: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
    let mut bars = 0;
    // SAFETY: `handle` valid dari `WlanOpenHandle`; memori `list_ptr` dibebaskan dengan `WlanFreeMemory`.
    unsafe {
        if WlanEnumInterfaces(handle, None, &mut list_ptr) == 0 && !list_ptr.is_null() {
            let count = (*list_ptr).dwNumberOfItems as usize;
            let base = (*list_ptr).InterfaceInfo.as_ptr();
            for i in 0..count {
                let info = &*base.add(i);
                if info.isState != wlan_interface_state_connected {
                    continue;
                }
                let mut data_size: u32 = 0;
                let mut data_ptr: *mut c_void = std::ptr::null_mut();
                let mut opcode_type = WLAN_OPCODE_VALUE_TYPE(0);
                if WlanQueryInterface(
                    handle,
                    &info.InterfaceGuid,
                    wlan_intf_opcode_current_connection,
                    None,
                    &mut data_size,
                    &mut data_ptr,
                    Some(&mut opcode_type),
                ) == 0
                    && !data_ptr.is_null()
                {
                    let conn = &*(data_ptr as *const WLAN_CONNECTION_ATTRIBUTES);
                    let q = conn.wlanAssociationAttributes.wlanSignalQuality;
                    // Ambang disesuaikan agar lebih mendekati indikator sinyal Windows 10.
                    bars = match q {
                        0..=40 => 1,
                        41..=74 => 2,
                        _ => 3,
                    };
                    WlanFreeMemory(data_ptr);
                    break;
                }
            }
            WlanFreeMemory(list_ptr as *const c_void);
        }
        let _ = WlanCloseHandle(handle, None);
    }
    bars
}

/// Level volume master Windows (0..=100) dan status mute.
/// Bila gagal membaca (mis. tidak ada perangkat audio), mengembalikan `(100, false)`.
pub fn volume_state() -> (i32, bool) {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };

    // SAFETY: panggilan COM standar pada thread UI; kegagalan ditangani dengan Result.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return (100, false);
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return (100, false);
        };
        let Ok(vol): windows::core::Result<IAudioEndpointVolume> =
            device.Activate(CLSCTX_ALL, None)
        else {
            return (100, false);
        };
        let level = vol
            .GetMasterVolumeLevelScalar()
            .map(|v| (v * 100.0).round().clamp(0.0, 100.0) as i32)
            .unwrap_or(100);
        let muted = vol.GetMute().map(|m| m.as_bool()).unwrap_or(false);
        (level, muted)
    }
}
