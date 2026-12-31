//! Pemantauan ketahanan shell (D37, D26): `TaskbarCreated`, perubahan layar/DPI, dan bangun sleep.
//! Memakai jendela top-level tersembunyi (bukan `HWND_MESSAGE`) agar menerima broadcast Windows.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, MSG,
    PBT_APMRESUMEAUTOMATIC, PostMessageW, RegisterClassW, RegisterWindowMessageW, TranslateMessage,
    WINDOW_EX_STYLE, WM_CLOSE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_POWERBROADCAST, WNDCLASSW,
    WS_OVERLAPPED,
};
use windows::core::{PCWSTR, w};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellEvent {
    TaskbarCreated,
    DisplayChanged,
    Resume,
}

type EventCb = Box<dyn Fn(ShellEvent) + Send + 'static>;
static EVENT_CB: Mutex<Option<EventCb>> = Mutex::new(None);
static WATCH_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);

fn emit(ev: ShellEvent) {
    if let Ok(guard) = EVENT_CB.lock()
        && let Some(cb) = guard.as_ref()
    {
        cb(ev);
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let tc = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    if tc != 0 && msg == tc {
        emit(ShellEvent::TaskbarCreated);
    } else if msg == WM_DISPLAYCHANGE || msg == WM_DPICHANGED {
        emit(ShellEvent::DisplayChanged);
    } else if msg == WM_POWERBROADCAST && wparam.0 as u32 == PBT_APMRESUMEAUTOMATIC {
        emit(ShellEvent::Resume);
    }
    // SAFETY: diteruskan ke handler default Win32.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

pub fn start(on_event: impl Fn(ShellEvent) + Send + 'static) {
    if WATCH_HWND.load(Ordering::SeqCst) != 0 {
        return;
    }
    if let Ok(mut guard) = EVENT_CB.lock() {
        *guard = Some(Box::new(on_event));
    }
    let _ = std::thread::Builder::new()
        .name("mashell-resilience".into())
        .spawn(|| {
            // SAFETY: jendela top-level tersembunyi lokal proses untuk menerima pesan broadcast Windows.
            unsafe {
                let tc_msg = RegisterWindowMessageW(w!("TaskbarCreated"));
                TASKBAR_CREATED_MSG.store(tc_msg, Ordering::Relaxed);

                let class_name = w!("MashellShellWatch");
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(wnd_proc),
                    lpszClassName: class_name,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
                let Ok(hwnd) = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class_name,
                    PCWSTR::null(),
                    WS_OVERLAPPED,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    None,
                    None,
                ) else {
                    crate::log::warn("gagal membuat jendela pantau ketahanan shell");
                    return;
                };
                WATCH_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, Some(hwnd), 0, 0).as_bool() {
                    if msg.message == WM_CLOSE {
                        let _ = DestroyWindow(hwnd);
                        break;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                WATCH_HWND.store(0, Ordering::SeqCst);
            }
        });
}

pub fn stop() {
    let h = WATCH_HWND.swap(0, Ordering::SeqCst);
    if h != 0 {
        // SAFETY: `h` adalah HWND jendela milik proses ini.
        unsafe {
            let _ = PostMessageW(Some(HWND(h as *mut c_void)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    if let Ok(mut guard) = EVENT_CB.lock() {
        *guard = None;
    }
}
