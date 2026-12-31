//! Membuka URI/aplikasi lewat shell Windows.

use std::ffi::c_void;
use std::iter::once;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::UI::Shell::{
    CSIDL_BITBUCKET, SHCNE_CREATE, SHCNE_DELETE, SHCNE_RENAMEITEM, SHCNE_RMDIR, SHCNE_UPDATEITEM,
    SHCNRF_InterruptLevel, SHCNRF_ShellLevel, SHChangeNotifyDeregister, SHChangeNotifyEntry,
    SHChangeNotifyRegister, SHEmptyRecycleBinW, SHGetFolderLocation, SHQUERYRBINFO,
    SHQueryRecycleBinW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, GetWindowRect, HWND_MESSAGE, MF_GRAYED,
    MF_SEPARATOR, MF_STRING, MSG, PostMessageW, RegisterClassW, SW_SHOWNORMAL, SetForegroundWindow,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_TOPALIGN, TrackPopupMenu,
    TranslateMessage, WINDOW_EX_STYLE, WM_APP, WM_CLOSE, WM_DESTROY, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::{PCWSTR, w};

/// Pisahkan `target` yang mungkin berupa `"C:\path\app.exe" --arg=1` menjadi `(file, args)`.
fn split_target(target: &str) -> (&str, Option<&str>) {
    let t = target.trim();
    if let Some(rest) = t.strip_prefix('"')
        && let Some(end) = rest.find('"')
    {
        let file = &rest[..end];
        let args = rest[end + 1..].trim();
        return (file, (!args.is_empty()).then_some(args));
    }
    (t, None)
}

/// Membuka `target` (URI seperti `ms-settings:sound`, path file, atau `"exe" --args`).
/// `Err` berisi kode `ShellExecuteW` (mis. 2 = berkas tidak ditemukan, 31 = tidak ada aplikasi terkait).
pub fn open(target: &str) -> Result<(), isize> {
    let (file, args) = split_target(target);
    let wide_file: Vec<u16> = file.encode_utf16().chain(once(0)).collect();
    let wide_args: Option<Vec<u16>> = args.map(|a| a.encode_utf16().chain(once(0)).collect());
    let params = wide_args
        .as_ref()
        .map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));
    // SAFETY: `wide_file` dan `wide_args` berakhir null dan hidup selama panggilan.
    let h = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide_file.as_ptr()),
            params,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Dokumentasi: nilai > 32 berarti sukses.
    let code = h.0 as isize;
    if code > 32 { Ok(()) } else { Err(code) }
}

/// Membuka `target` dengan hak administrator (`runas`).
pub fn open_as_admin(target: &str) -> Result<(), isize> {
    let (file, args) = split_target(target);
    let wide_file: Vec<u16> = file.encode_utf16().chain(once(0)).collect();
    let wide_args: Option<Vec<u16>> = args.map(|a| a.encode_utf16().chain(once(0)).collect());
    let params = wide_args
        .as_ref()
        .map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));
    // SAFETY: `wide_file` dan `wide_args` berakhir null dan hidup selama panggilan.
    let h = unsafe {
        ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(wide_file.as_ptr()),
            params,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = h.0 as isize;
    if code > 32 { Ok(()) } else { Err(code) }
}

/// Jalankan salinan program ini dengan argumen `arg`, tanpa jendela dan berprioritas rendah.
/// Dipakai untuk pekerjaan berat sesaat (pemindaian ikon) di proses terpisah supaya
/// memorinya langsung kembali ke sistem saat proses anak selesai.
pub fn spawn_self_hidden(arg: &str) -> Option<std::process::Child> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    let exe = std::env::current_exe().ok()?;
    std::process::Command::new(exe)
        .arg(arg)
        .creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS)
        .spawn()
        .ok()
}

/// Jalankan program konsol tanpa jendela dan tunggu selesai. `Some((sukses, stdout))`, atau `None`
/// bila program tidak bisa dijalankan. Dipakai untuk `curl.exe` (pembaruan).
pub fn run_hidden(program: &str, args: &[&str]) -> Option<(bool, String)> {
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    let out = std::process::Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS)
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// Jumlah item di Recycle Bin semua drive, atau `None` bila pertanyaan gagal.
pub fn recycle_bin_items() -> Option<u64> {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` lokal dengan `cbSize` terisi dan hidup selama panggilan. Path null berarti semua drive.
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.ok()?;
    Some(info.i64NumItems.max(0) as u64)
}

/// Kosongkan Recycle Bin di semua drive dengan dialog konfirmasi bawaan Windows (flag `0`).
pub fn empty_recycle_bin(owner_hwnd: isize) {
    let h = HWND(owner_hwnd as *mut c_void);
    // SAFETY: `h` adalah HWND jendela dock; path null berarti semua drive; flag 0 menampilkan dialog konfirmasi.
    unsafe {
        let _ = SHEmptyRecycleBinW(Some(h), PCWSTR::null(), 0);
    }
}

const WM_RECYCLE_BIN_CHANGED: u32 = WM_APP + 20;
static BIN_WATCH_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static BIN_CHANGE_CB: std::sync::Mutex<Option<Box<dyn Fn() + Send + 'static>>> =
    std::sync::Mutex::new(None);

unsafe extern "system" fn bin_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_RECYCLE_BIN_CHANGED => {
            if let Ok(guard) = BIN_CHANGE_CB.lock()
                && let Some(cb) = guard.as_ref()
            {
                cb();
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            // SAFETY: `hwnd` adalah jendela pesan milik thread ini.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => LRESULT(0),
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Mulai memantau perubahan Recycle Bin secara realtime lewat `SHChangeNotifyRegister` (Q20 / D48)
/// pada jendela pesan tersembunyi di thread latar belakang.
pub fn start_recycle_bin_watch(on_change: impl Fn() + Send + 'static) -> bool {
    if BIN_WATCH_HWND.load(std::sync::atomic::Ordering::SeqCst) != 0 {
        return true;
    }
    if let Ok(mut guard) = BIN_CHANGE_CB.lock() {
        *guard = Some(Box::new(on_change));
    }
    let spawned = std::thread::Builder::new()
        .name("mashell-bin-watch".into())
        .spawn(|| {
            // SAFETY: membuat jendela message-only lokal dan mendaftarkan notifikasi Recycle Bin.
            unsafe {
                let class_name = w!("MashellBinWatch");
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(bin_wnd_proc),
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
                    Some(HWND_MESSAGE),
                    None,
                    None,
                    None,
                ) else {
                    crate::log::warn("gagal membuat jendela pantau Recycle Bin");
                    return;
                };
                BIN_WATCH_HWND.store(hwnd.0 as isize, std::sync::atomic::Ordering::SeqCst);

                let reg_id =
                    if let Ok(pidl) = SHGetFolderLocation(None, CSIDL_BITBUCKET as i32, None, 0) {
                        let entry = SHChangeNotifyEntry {
                            pidl,
                            fRecursive: true.into(),
                        };
                        SHChangeNotifyRegister(
                            hwnd,
                            SHCNRF_ShellLevel | SHCNRF_InterruptLevel,
                            (SHCNE_CREATE
                                | SHCNE_DELETE
                                | SHCNE_RMDIR
                                | SHCNE_RENAMEITEM
                                | SHCNE_UPDATEITEM)
                                .0 as i32,
                            WM_RECYCLE_BIN_CHANGED,
                            1,
                            &entry,
                        )
                    } else {
                        0
                    };

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, Some(hwnd), 0, 0).as_bool() {
                    if msg.message == WM_CLOSE {
                        let _ = DestroyWindow(hwnd);
                        break;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                if reg_id != 0 {
                    let _ = SHChangeNotifyDeregister(reg_id);
                }
                BIN_WATCH_HWND.store(0, std::sync::atomic::Ordering::SeqCst);
            }
        });
    spawned.is_ok()
}

/// Hentikan pemantauan Recycle Bin realtime.
pub fn stop_recycle_bin_watch() {
    let h = BIN_WATCH_HWND.swap(0, std::sync::atomic::Ordering::SeqCst);
    if h != 0 {
        // SAFETY: `h` adalah HWND jendela pesan pantau milik proses ini.
        unsafe {
            let _ = PostMessageW(Some(HWND(h as *mut c_void)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    if let Ok(mut guard) = BIN_CHANGE_CB.lock() {
        *guard = None;
    }
}

/// Tampilkan menu popup native Windows di posisi kursor (di atas kursor karena dock di bawah).
/// Setiap item berupa `(id, label, enabled)`. `id == 0` menampilkan garis pemisah.
/// Mengembalikan `Some(id)` bila pengguna memilih item, atau `None` bila menu dibatalkan.
pub fn show_popup_menu(owner_hwnd: isize, items: &[(u32, &str, bool)]) -> Option<u32> {
    track_popup_menu(owner_hwnd, items, false)
}

/// Tampilkan menu popup native Windows tepat di bawah jendela pemilik (untuk topbar).
/// Setiap item berupa `(id, label, enabled)`. `id == 0` menampilkan garis pemisah.
/// Mengembalikan `Some(id)` bila pengguna memilih item, atau `None` bila menu dibatalkan.
pub fn show_popup_menu_below(owner_hwnd: isize, items: &[(u32, &str, bool)]) -> Option<u32> {
    track_popup_menu(owner_hwnd, items, true)
}

fn track_popup_menu(
    owner_hwnd: isize,
    items: &[(u32, &str, bool)],
    below_owner: bool,
) -> Option<u32> {
    let h = HWND(owner_hwnd as *mut c_void);
    // SAFETY: handle menu dibuat dan selalu dihancurkan di akhir fungsi.
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for &(id, label, enabled) in items {
            if id == 0 && label.is_empty() {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            } else {
                let wide: Vec<u16> = label.encode_utf16().chain(once(0)).collect();
                let mut flags = MF_STRING;
                if !enabled || id == 0 {
                    flags |= MF_GRAYED;
                }
                let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(wide.as_ptr()));
            }
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let align = if below_owner {
            let mut rc = RECT::default();
            if GetWindowRect(h, &mut rc).is_ok() {
                pt.y = rc.bottom;
            }
            TPM_LEFTALIGN | TPM_TOPALIGN
        } else {
            TPM_LEFTALIGN | TPM_BOTTOMALIGN
        };
        // Syarat MSDN agar menu otomatis menutup saat klik di luar.
        let _ = SetForegroundWindow(h);
        let cmd = TrackPopupMenu(
            menu,
            align | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            Some(0),
            h,
            None,
        );
        let _ = DestroyMenu(menu);
        let id = cmd.0 as u32;
        if id != 0 { Some(id) } else { None }
    }
}
