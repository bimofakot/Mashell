//! Sembunyikan & pulihkan taskbar Windows penuh (D26).
//! Wajib dipanggil `restore()` saat keluar normal, panic, Ctrl+Alt+Q, dan `--restore-taskbar`.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetClassNameW, SW_HIDE, SW_SHOW, ShowWindow,
};
use windows::core::{BOOL, w};

static HIDDEN_BY_US: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn collect_secondary(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut cls = [0u16; 64];
    // SAFETY: `hwnd` dari EnumWindows, `cls` buffer lokal.
    let len = unsafe { GetClassNameW(hwnd, &mut cls) };
    if len > 0 {
        let name = String::from_utf16_lossy(&cls[..len as usize]);
        if name == "Shell_SecondaryTrayWnd" {
            // SAFETY: `lparam` adalah pointer ke `Vec<HWND>` milik pemanggil.
            let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
            list.push(hwnd);
        }
    }
    true.into()
}

fn all_taskbar_hwnds() -> Vec<HWND> {
    let mut out = Vec::new();
    // SAFETY: FindWindowW & EnumWindows aman pada thread mana pun.
    unsafe {
        if let Ok(main_tb) = FindWindowW(w!("Shell_TrayWnd"), None)
            && !main_tb.0.is_null()
        {
            out.push(main_tb);
        }
        let _ = EnumWindows(
            Some(collect_secondary),
            LPARAM(&mut out as *mut Vec<HWND> as isize),
        );
    }
    out
}

pub fn hide() {
    let hwnds = all_taskbar_hwnds();
    if hwnds.is_empty() {
        return;
    }
    for h in hwnds {
        // SAFETY: `h` adalah HWND taskbar milik Explorer.
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
    HIDDEN_BY_US.store(true, Ordering::SeqCst);
}

pub fn restore() {
    if !HIDDEN_BY_US.swap(false, Ordering::SeqCst) {
        return;
    }
    force_restore();
}

/// Pulihkan taskbar tanpa memeriksa flag (dipakai `--restore-taskbar`).
pub fn force_restore() {
    for h in all_taskbar_hwnds() {
        // SAFETY: `h` adalah HWND taskbar milik Explorer.
        unsafe {
            let _ = ShowWindow(h, SW_SHOW);
        }
    }
    let _ = std::ptr::null::<c_void>();
}
