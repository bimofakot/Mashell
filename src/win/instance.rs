//! Sinyal keluar antarproses lewat named event (D43). Instance yang berjalan menunggu event ini;
//! `mashell --quit` dan installer menyalakannya, sehingga appbar sempat dilepas sebelum proses berhenti.
//! Nama event harus sama dengan yang ada di `installer/mashell.iss`.

use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
};
use windows::core::{PCWSTR, w};

const QUIT_EVENT: PCWSTR = w!("Local\\MashellQuit");

/// Buat event keluar dan panggil `on_quit` (di thread sendiri) saat dinyalakan. Handle sengaja
/// tidak ditutup: event harus ada selama proses hidup.
pub fn listen(on_quit: impl FnOnce() + Send + 'static) {
    // SAFETY: nama berupa literal berakhiran null, tanpa atribut keamanan khusus.
    let Ok(handle) = (unsafe { CreateEventW(None, true, false, QUIT_EVENT) }) else {
        crate::log::warn("event keluar gagal dibuat");
        return;
    };
    let raw = handle.0 as isize;
    let spawned = std::thread::Builder::new()
        .name("quit-event".into())
        .spawn(move || {
            // SAFETY: handle dibuat di atas dan tidak pernah ditutup.
            let wait = unsafe { WaitForSingleObject(HANDLE(raw as *mut c_void), INFINITE) };
            if wait == WAIT_OBJECT_0 {
                on_quit();
            }
        });
    if spawned.is_err() {
        crate::log::warn("thread event keluar gagal dibuat");
    }
}

fn open_event() -> Option<HANDLE> {
    // SAFETY: nama berupa literal berakhiran null.
    unsafe { OpenEventW(EVENT_MODIFY_STATE, false, QUIT_EVENT) }.ok()
}

fn close(handle: HANDLE) {
    // SAFETY: handle berasal dari `open_event` dan ditutup sekali.
    let _ = unsafe { CloseHandle(handle) };
}

/// Minta semua instance keluar dan tunggu. `true` bila tidak ada lagi yang berjalan.
pub fn request_quit(timeout: Duration) -> bool {
    let Some(handle) = open_event() else {
        return true;
    };
    // SAFETY: handle valid dengan hak EVENT_MODIFY_STATE.
    let _ = unsafe { SetEvent(handle) };
    close(handle);
    let start = Instant::now();
    // Event hilang sendiri saat proses pemiliknya selesai.
    while let Some(h) = open_event() {
        close(h);
        if start.elapsed() > timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    true
}
