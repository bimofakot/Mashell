//! Membuka URI/aplikasi lewat shell Windows.

use std::ffi::c_void;
use std::iter::once;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHQUERYRBINFO, SHQueryRecycleBinW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, MF_GRAYED, MF_SEPARATOR, MF_STRING,
    SW_SHOWNORMAL, SetForegroundWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY,
    TPM_RETURNCMD, TrackPopupMenu,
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

/// Tampilkan menu popup native Windows di posisi kursor (di atas kursor karena dock di bawah).
/// Setiap item berupa `(id, label, enabled)`. `id == 0` menampilkan garis pemisah.
/// Mengembalikan `Some(id)` bila pengguna memilih item, atau `None` bila menu dibatalkan.
pub fn show_popup_menu(owner_hwnd: isize, items: &[(u32, &str, bool)]) -> Option<u32> {
    let h = HWND(owner_hwnd as *mut c_void);
    // SAFETY: handle menu dibuat dan selalu dihancurkan di akhir fungsi.
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for &(id, label, enabled) in items {
            if id == 0 {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            } else {
                let wide: Vec<u16> = label.encode_utf16().chain(once(0)).collect();
                let mut flags = MF_STRING;
                if !enabled {
                    flags |= MF_GRAYED;
                }
                let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(wide.as_ptr()));
            }
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        // Syarat MSDN agar menu otomatis menutup saat klik di luar.
        let _ = SetForegroundWindow(h);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD | TPM_NONOTIFY,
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
