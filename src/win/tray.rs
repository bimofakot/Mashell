//! System tray minimal (D51): membaca ikon tray dari `ToolbarWindow32` milik `Shell_TrayWnd`
//! dan `NotifyIconOverflowWindow` saat diminta (0% beban saat idle), lalu meneruskan klik ke pemilik ikon.

use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_VM_OPERATION, PROCESS_VM_READ};
use windows::Win32::UI::Controls::{TB_BUTTONCOUNT, TB_GETBUTTON, TBBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetWindowThreadProcessId, PostMessageW, SendMessageW, WM_LBUTTONUP,
    WM_RBUTTONUP,
};
use windows::core::{PCWSTR, w};

#[derive(Debug, Clone)]
pub struct TrayIconItem {
    pub label: String,
    pub owner_hwnd: isize,
    pub callback_msg: u32,
    pub icon_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct TrayData {
    hwnd: u64,
    uid: u32,
    ucallback_message: u32,
}

fn find_toolbar_in(parent: HWND) -> Option<HWND> {
    if parent.0.is_null() {
        return None;
    }
    // SAFETY: mencari anak standar Explorer (`TrayNotifyWnd` -> `SysPager` -> `ToolbarWindow32`
    // atau langsung `ToolbarWindow32` di `NotifyIconOverflowWindow`).
    unsafe {
        if let Ok(direct) = FindWindowExW(Some(parent), None, w!("ToolbarWindow32"), PCWSTR::null())
            && !direct.0.is_null()
        {
            return Some(direct);
        }
        let notify = FindWindowExW(Some(parent), None, w!("TrayNotifyWnd"), PCWSTR::null()).ok()?;
        if let Ok(direct) = FindWindowExW(Some(notify), None, w!("ToolbarWindow32"), PCWSTR::null())
            && !direct.0.is_null()
        {
            return Some(direct);
        }
        let pager = FindWindowExW(Some(notify), None, w!("SysPager"), PCWSTR::null()).ok()?;
        let tb = FindWindowExW(Some(pager), None, w!("ToolbarWindow32"), PCWSTR::null()).ok()?;
        (!tb.0.is_null()).then_some(tb)
    }
}

fn is_builtin_system_tray(label: &str) -> bool {
    let low = label.to_ascii_lowercase();
    low.is_empty()
        || low.contains("speakers")
        || low.contains("volume")
        || low.contains("network")
        || low.contains("wi-fi")
        || low.contains("internet access")
        || low.contains("action center")
        || low.contains("notification")
        || low.contains("battery")
        || low.contains("clock")
}

fn collect_from_toolbar(tb: HWND, out: &mut Vec<TrayIconItem>) {
    // SAFETY: membaca daftar `TBBUTTON` dari proses Explorer x64 via VirtualAllocEx + ReadProcessMemory.
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(tb, Some(&mut pid));
        if pid == 0 {
            return;
        }
        let count = SendMessageW(tb, TB_BUTTONCOUNT, Some(WPARAM(0)), Some(LPARAM(0))).0;
        if count <= 0 || count > 128 {
            return;
        }
        let Ok(proc_h) = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ, false, pid) else {
            return;
        };
        let buf_size = size_of::<TBBUTTON>().max(512);
        let remote = VirtualAllocEx(
            proc_h,
            None,
            buf_size,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        if remote.is_null() {
            let _ = CloseHandle(proc_h);
            return;
        }

        for idx in 0..count {
            let ok = SendMessageW(
                tb,
                TB_GETBUTTON,
                Some(WPARAM(idx as usize)),
                Some(LPARAM(remote as isize)),
            )
            .0;
            if ok == 0 {
                continue;
            }
            let mut btn: TBBUTTON = std::mem::zeroed();
            if ReadProcessMemory(
                proc_h,
                remote,
                &mut btn as *mut TBBUTTON as *mut c_void,
                size_of::<TBBUTTON>(),
                None,
            )
            .is_err()
            {
                continue;
            }
            if btn.dwData == 0 {
                continue;
            }
            let mut td: TrayData = std::mem::zeroed();
            if ReadProcessMemory(
                proc_h,
                btn.dwData as *const c_void,
                &mut td as *mut TrayData as *mut c_void,
                size_of::<TrayData>(),
                None,
            )
            .is_err()
            {
                continue;
            }
            let mut tip_buf = [0u16; 128];
            let mut label = String::new();
            if btn.iString > 0
                && ReadProcessMemory(
                    proc_h,
                    btn.iString as *const c_void,
                    tip_buf.as_mut_ptr() as *mut c_void,
                    tip_buf.len() * 2,
                    None,
                )
                .is_ok()
            {
                let nul = tip_buf
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(tip_buf.len());
                label = String::from_utf16_lossy(&tip_buf[..nul])
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_owned();
            }
            if is_builtin_system_tray(&label) {
                continue;
            }
            if !out
                .iter()
                .any(|x| x.owner_hwnd == td.hwnd as isize && x.icon_id == td.uid)
            {
                out.push(TrayIconItem {
                    label,
                    owner_hwnd: td.hwnd as isize,
                    callback_msg: td.ucallback_message,
                    icon_id: td.uid,
                });
            }
        }

        let _ = VirtualFreeEx(proc_h, remote, 0, MEM_RELEASE);
        let _ = CloseHandle(proc_h);
    }
}

pub fn list_icons() -> Vec<TrayIconItem> {
    let mut out = Vec::new();
    // SAFETY: mencari `Shell_TrayWnd` & `NotifyIconOverflowWindow`.
    unsafe {
        if let Ok(main_tb) = FindWindowW(w!("Shell_TrayWnd"), None)
            && let Some(tb) = find_toolbar_in(main_tb)
        {
            collect_from_toolbar(tb, &mut out);
        }
        if let Ok(overflow) = FindWindowW(w!("NotifyIconOverflowWindow"), None)
            && let Some(tb) = find_toolbar_in(overflow)
        {
            collect_from_toolbar(tb, &mut out);
        }
    }
    out
}

pub fn activate(item: &TrayIconItem, right_click: bool) {
    if item.owner_hwnd == 0 || item.callback_msg == 0 {
        return;
    }
    let msg = if right_click {
        WM_RBUTTONUP
    } else {
        WM_LBUTTONUP
    };
    // SAFETY: mengirim pesan klik tray standar Win32 ke jendela pemilik ikon.
    unsafe {
        let _ = PostMessageW(
            Some(HWND(item.owner_hwnd as *mut c_void)),
            item.callback_msg,
            WPARAM(item.icon_id as usize),
            LPARAM(msg as isize),
        );
    }
}
