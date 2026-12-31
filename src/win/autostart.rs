//! Autostart opt-in per-pengguna lewat Registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (D27).

use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW,
};
use windows::core::{PCWSTR, w};

const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE_NAME: PCWSTR = w!("Mashell");

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn is_enabled() -> bool {
    // SAFETY: membuka kunci HKCU untuk baca, lalu ditutup.
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, Some(0), KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let ok = RegQueryValueExW(hkey, VALUE_NAME, None, None, None, None).is_ok();
        let _ = RegCloseKey(hkey);
        ok
    }
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    // SAFETY: membuka kunci HKCU user-level (tanpa admin) dan menulis/menghapus nilai `"Mashell"`.
    unsafe {
        let mut hkey = Default::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, Some(0), KEY_WRITE, &mut hkey)
            .ok()
            .map_err(|e| format!("gagal membuka Run key: {e}"))?;

        let res = if enable {
            let exe =
                std::env::current_exe().map_err(|e| format!("gagal membaca path exe: {e}"))?;
            let quoted = format!("\"{}\"", exe.to_string_lossy());
            let wide = to_wide_null(&quoted);
            let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, VALUE_NAME, Some(0), REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| format!("gagal menulis autostart: {e}"))
        } else {
            let _ = RegDeleteValueW(hkey, VALUE_NAME);
            Ok(())
        };
        let _ = RegCloseKey(hkey);
        res
    }
}
