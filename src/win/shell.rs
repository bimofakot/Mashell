//! Membuka URI/aplikasi lewat shell Windows.

use std::iter::once;
use windows::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

/// Membuka `target` (URI seperti `ms-settings:sound` atau path file). `Err` berisi kode `ShellExecuteW`
/// (mis. 2 = berkas tidak ditemukan, 31 = tidak ada aplikasi terkait).
pub fn open(target: &str) -> Result<(), isize> {
    let wide: Vec<u16> = target.encode_utf16().chain(once(0)).collect();
    // SAFETY: `wide` berakhir null dan hidup selama panggilan.
    let h = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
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
