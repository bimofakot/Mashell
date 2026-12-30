//! Logika murni dock (tanpa Win32 dan tanpa Slint, jadi bisa dites di Linux): menyusun deretan ikon
//! dari pin di `config.toml` dan jendela yang sedang terbuka, sesuai D34.
//!
//! - Pin tampil lebih dulu menurut urutan config, lalu aplikasi lain.
//! - Jendela dikelompokkan per exe, dihitung, dan daftar HWND-nya dibawa untuk klik (`click_action`).
//! - Urutan aplikasi lain TETAP: yang baru muncul ditaruh di akhir, tidak ikut urutan z-order
//!   (yang berubah tiap fokus pindah).

use crate::appcache::AppRaw;
use crate::config::{DockMode, Pin};
use crate::win::window_filter::pin_matches;
use crate::win::windows_watch::AppWindow;
use std::path::{Path, PathBuf};

/// Persegi panjang layar dalam piksel fisik.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Apakah dua persegi panjang saling tumpang tindih.
pub fn rects_overlap(a: ScreenRect, b: ScreenRect) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

/// Apakah kursor berada di area pemicu dock (hanya rentang horizontal dock, bukan seluruh tepi bawah).
/// Bila dock sedang tampil (`visible = true`), area diperluas ke atas mencakup tinggi pil dock.
pub fn cursor_in_dock_zone(
    cursor: (i32, i32),
    dock_rect: ScreenRect,
    screen_h: i32,
    edge_px: i32,
    visible: bool,
) -> bool {
    let (cx, cy) = cursor;
    let in_x = cx >= dock_rect.left && cx <= dock_rect.right;
    if !in_x {
        return false;
    }
    if visible {
        cy >= dock_rect.top && cy <= screen_h
    } else {
        cy >= screen_h.saturating_sub(edge_px) && cy <= screen_h
    }
}

/// Keputusan apakah dock perlu disembunyikan (D47 / Q19).
pub fn should_hide_dock(
    mode: DockMode,
    dock_rect: ScreenRect,
    window_rects: &[ScreenRect],
    fullscreen_active: bool,
    cursor_at_edge: bool,
) -> bool {
    if cursor_at_edge {
        return false;
    }
    match mode {
        DockMode::Always => false,
        DockMode::AutoHide => true,
        DockMode::Intellihide => {
            fullscreen_active || window_rects.iter().any(|&r| rects_overlap(dock_rect, r))
        }
    }
}

/// Pisahkan jendela Recycle Bin dari daftar jendela aplikasi lain (Q20 / D48),
/// supaya ikon Recycle Bin melacak status aktifnya sendiri dan tidak dihitung sebagai File Explorer.
pub fn partition_recycle_bin(windows: &[AppWindow]) -> (Vec<AppWindow>, Vec<isize>) {
    let mut others = Vec::with_capacity(windows.len());
    let mut bin_hwnds = Vec::new();
    for w in windows {
        if is_recycle_bin_title(&w.title) {
            bin_hwnds.push(w.hwnd);
        } else {
            others.push(w.clone());
        }
    }
    (others, bin_hwnds)
}

/// Satu ikon di dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// Indeks pin di config, `None` untuk aplikasi yang tidak di-pin.
    pub pin: Option<usize>,
    /// Nama tampilan (nama pin, atau nama exe untuk aplikasi lain).
    pub name: String,
    /// Path exe / target pin (dipakai menu klik kanan untuk Pin / Buka jendela baru). Kosong bila tak terbaca.
    pub target: String,
    /// Jumlah jendela terbuka. 0 berarti pin yang belum berjalan.
    pub count: usize,
    /// Salah satu jendelanya sedang jadi latar depan.
    pub active: bool,
    /// HWND jendela slot ini, urutan z dari atas (yang terbaru dipakai dulu). Kosong bila belum berjalan.
    pub hwnds: Vec<isize>,
}

/// Yang dikerjakan saat sebuah ikon diklik.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickAction {
    /// Buka aplikasi pin ke-n (belum berjalan).
    Launch(usize),
    /// Aktifkan jendela ini.
    Activate(isize),
    /// Minimalkan jendela ini (satu-satunya jendela slot, dan sedang di depan).
    Minimize(isize),
    /// Tidak ada yang bisa dilakukan (aplikasi non-pin tanpa jendela, sudah tutup).
    Nothing,
}

/// Pilih jendela yang diaktifkan. Bila salah satunya sedang di latar depan, klik berganti ke jendela
/// berikutnya menurut urutan HWND (tetap, tidak ikut z-order yang berubah tiap fokus pindah), melingkar.
/// Bila tidak, jendela paling atas di z-order.
pub fn pick_window(hwnds: &[isize], foreground: isize) -> Option<isize> {
    if !hwnds.contains(&foreground) {
        return hwnds.first().copied();
    }
    let mut sorted = hwnds.to_vec();
    sorted.sort_unstable();
    let at = sorted.iter().position(|&h| h == foreground)?;
    Some(sorted[(at + 1) % sorted.len()])
}

/// Tentukan aksi klik untuk `slot`, dengan `foreground` = jendela latar depan saat ini.
pub fn click_action(slot: &Slot, foreground: isize) -> ClickAction {
    if let [only] = slot.hwnds[..]
        && only == foreground
    {
        return ClickAction::Minimize(only);
    }
    match pick_window(&slot.hwnds, foreground) {
        Some(h) => ClickAction::Activate(h),
        None => slot.pin.map_or(ClickAction::Nothing, ClickAction::Launch),
    }
}

/// Ingatan urutan aplikasi non-pin antar pembaruan.
#[derive(Default)]
pub struct DockState {
    /// Kunci exe (huruf kecil) menurut urutan pertama kali muncul. Dibuang saat aplikasinya tutup semua.
    others: Vec<String>,
}

struct Other {
    key: String,
    name: String,
    target: String,
    hwnds: Vec<isize>,
    active: bool,
}

fn exe_stem(exe: &str) -> String {
    let file = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    match file.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("exe") && !stem.is_empty() => stem.to_owned(),
        _ => file.to_owned(),
    }
}

/// Apakah AUMID menandakan jendela PWA/web app berbasis Chromium (mis. `Chrome._crx_<id>`).
pub fn is_pwa_aumid(aumid: &str) -> bool {
    pwa_app_id(aumid).is_some()
}

/// Ekstrak app-id dari AUMID PWA berbasis Chromium (mis. `Chrome._crx_abc123` -> `Some("abc123")`).
pub fn pwa_app_id(aumid: &str) -> Option<&str> {
    let lower = aumid.to_ascii_lowercase();
    let idx = lower.find("._crx_")?;
    let start = idx + "._crx_".len();
    let raw = &aumid[start..];
    // Ambil bagian app-id sebelum spasi/pemisah lain bila ada.
    let id = raw.split_whitespace().next().unwrap_or(raw).trim();
    (!id.is_empty()).then_some(id)
}

/// Target peluncuran untuk PWA Chromium (path exe ber-kutip + `--app-id=<id>`).
pub fn pwa_target(exe: &str, aumid: &str) -> Option<String> {
    let id = pwa_app_id(aumid)?.to_ascii_lowercase();
    Some(format!("\"{exe}\" --app-id={id}"))
}

impl DockState {
    pub fn compute(&mut self, pins: &[Pin], windows: &[AppWindow], foreground: isize) -> Vec<Slot> {
        let mut slots: Vec<Slot> = pins
            .iter()
            .enumerate()
            .map(|(i, p)| Slot {
                pin: Some(i),
                name: p.name.clone(),
                target: p.target.clone(),
                count: 0,
                active: false,
                hwnds: Vec::new(),
            })
            .collect();
        let mut others: Vec<Other> = Vec::new();

        for w in windows {
            let is_fg = w.hwnd == foreground;
            let is_pwa = is_pwa_aumid(&w.aumid);
            if !is_pwa && let Some(i) = pins.iter().position(|p| pin_matches(&p.target, &w.exe)) {
                slots[i].count += 1;
                slots[i].active |= is_fg;
                slots[i].hwnds.push(w.hwnd);
                continue;
            }
            // Exe tidak terbaca (proses berhak admin): jangan digabung, tiap jendela berdiri sendiri.
            // PWA berbasis Chromium dipisah per kombinasi exe + AUMID agar tidak menyatu dengan browser.
            let (key, name, target) = if w.exe.is_empty() {
                (format!("hwnd:{}", w.hwnd), w.title.clone(), String::new())
            } else if is_pwa {
                let exe_key = w.exe.replace('/', "\\").to_ascii_lowercase();
                let aumid_key = w.aumid.to_ascii_lowercase();
                let display = if w.title.trim().is_empty() {
                    exe_stem(&w.exe)
                } else {
                    w.title.clone()
                };
                let target = pwa_target(&w.exe, &w.aumid).unwrap_or_else(|| w.exe.clone());
                (format!("{exe_key}\0{aumid_key}"), display, target)
            } else {
                (
                    w.exe.replace('/', "\\").to_ascii_lowercase(),
                    exe_stem(&w.exe),
                    w.exe.clone(),
                )
            };
            match others.iter_mut().find(|o| o.key == key) {
                Some(o) => {
                    o.hwnds.push(w.hwnd);
                    o.active |= is_fg;
                }
                None => others.push(Other {
                    key,
                    name,
                    target,
                    hwnds: vec![w.hwnd],
                    active: is_fg,
                }),
            }
        }

        // Buang yang sudah tutup, tambahkan yang baru di akhir.
        self.others.retain(|k| others.iter().any(|o| &o.key == k));
        for o in &others {
            if !self.others.contains(&o.key) {
                self.others.push(o.key.clone());
            }
        }
        for k in &self.others {
            if let Some(o) = others.iter().find(|o| &o.key == k) {
                slots.push(Slot {
                    pin: None,
                    name: o.name.clone(),
                    target: o.target.clone(),
                    count: o.hwnds.len(),
                    active: o.active,
                    hwnds: o.hwnds.clone(),
                });
            }
        }
        slots
    }
}

/// Apakah judul jendela merujuk ke folder Recycle Bin (bahasa Inggris atau Indonesia).
pub fn is_recycle_bin_title(title: &str) -> bool {
    let t = title.trim().to_ascii_lowercase();
    t == "recycle bin" || t == "keranjang sampah"
}

/// Apakah isi `pins.cache` memang dibuat dari daftar pin saat ini (nama dan target sama, urutan sama).
pub fn pins_match_cache(cached: &[AppRaw], pins: &[Pin]) -> bool {
    cached.len() == pins.len()
        && cached
            .iter()
            .zip(pins)
            .all(|(c, p)| c.name == p.name && c.path == p.target)
}

/// Folder tempat mencari exe yang ditulis tanpa path (mis. `notepad.exe`): PATH, lalu folder Windows.
#[cfg_attr(not(windows), allow(dead_code))] // dipakai pembuat ikon pin (Windows)
pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(root) = std::env::var_os("SystemRoot") {
        let root = PathBuf::from(root);
        dirs.push(root.join("System32"));
        dirs.push(root);
    }
    dirs
}

/// Cari file program untuk target pin. Target dengan path dipakai apa adanya, target tanpa path dicari
/// di `dirs` (tanpa ekstensi dicoba dengan `.exe`). `None` bila tidak ketemu atau bukan file.
#[cfg_attr(not(windows), allow(dead_code))] // dipakai pembuat ikon pin (Windows)
pub fn resolve_target(target: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    let t = target.trim().trim_matches('"');
    if t.is_empty() {
        return None;
    }
    if t.contains(['\\', '/']) {
        let p = PathBuf::from(t);
        return p.is_file().then_some(p);
    }
    let mut names = vec![t.to_owned()];
    if Path::new(t).extension().is_none() {
        names.push(format!("{t}.exe"));
    }
    dirs.iter()
        .flat_map(|d| names.iter().map(move |n| d.join(n)))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(name: &str, target: &str) -> Pin {
        Pin {
            name: name.into(),
            target: target.into(),
        }
    }

    fn win(hwnd: isize, exe: &str) -> AppWindow {
        AppWindow {
            hwnd,
            title: format!("jendela {hwnd}"),
            exe: exe.into(),
            aumid: String::new(),
        }
    }

    fn win_aumid(hwnd: isize, title: &str, exe: &str, aumid: &str) -> AppWindow {
        AppWindow {
            hwnd,
            title: title.into(),
            exe: exe.into(),
            aumid: aumid.into(),
        }
    }

    fn pins() -> Vec<Pin> {
        vec![
            pin("File Explorer", "explorer.exe"),
            pin("Chrome", r"C:\Chrome\chrome.exe"),
        ]
    }

    #[test]
    fn pin_selalu_tampil_walau_belum_berjalan() {
        let mut st = DockState::default();
        let s = st.compute(&pins(), &[], 0);
        assert_eq!(s.len(), 2);
        assert!(s.iter().all(|x| x.count == 0 && !x.active));
        assert_eq!(s[0].pin, Some(0));
    }

    #[test]
    fn jendela_dikelompokkan_per_exe_dan_dihitung() {
        let mut st = DockState::default();
        let w = [
            win(1, r"C:\Chrome\chrome.exe"),
            win(2, r"C:\Windows\explorer.exe"),
            win(3, r"c:\chrome\CHROME.EXE"),
        ];
        let s = st.compute(&pins(), &w, 3);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].count, s[0].active), (1, false));
        assert_eq!((s[1].count, s[1].active), (2, true));
    }

    #[test]
    fn aplikasi_lain_diurutkan_tetap_bukan_menurut_z_order() {
        let mut st = DockState::default();
        let a = win(10, r"C:\x\alpha.exe");
        let b = win(11, r"C:\x\beta.exe");
        let s = st.compute(&pins(), &[a.clone(), b.clone()], 0);
        assert_eq!(s[2].name, "alpha");
        assert_eq!(s[3].name, "beta");
        // z-order terbalik dan fokus pindah: urutan ikon tidak berubah.
        let s = st.compute(&pins(), &[b.clone(), a.clone()], 10);
        assert_eq!(s[2].name, "alpha");
        assert!(s[2].active);
        assert_eq!(s[3].name, "beta");
    }

    #[test]
    fn aplikasi_baru_di_akhir_dan_yang_tutup_dibuang() {
        let mut st = DockState::default();
        let a = win(10, r"C:\x\alpha.exe");
        let b = win(11, r"C:\x\beta.exe");
        let c = win(12, r"C:\x\gamma.exe");
        st.compute(&pins(), &[a.clone(), b.clone()], 0);
        let s = st.compute(&pins(), &[c.clone(), b.clone()], 0);
        let names: Vec<_> = s[2..].iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["beta", "gamma"]);
        // alpha dibuka lagi: masuk di akhir, bukan di posisi lamanya.
        let s = st.compute(&pins(), &[a, b, c], 0);
        let names: Vec<_> = s[2..].iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["beta", "gamma", "alpha"]);
    }

    #[test]
    fn exe_tak_terbaca_berdiri_sendiri() {
        let mut st = DockState::default();
        let s = st.compute(&pins(), &[win(5, ""), win(6, "")], 0);
        assert_eq!(s.len(), 4);
        assert_eq!(s[2].count, 1);
        assert_eq!(s[2].name, "jendela 5");
    }

    #[test]
    fn slot_membawa_hwnd_menurut_urutan_z() {
        let mut st = DockState::default();
        let w = [
            win(7, r"C:\Chrome\chrome.exe"),
            win(2, r"C:\Windows\explorer.exe"),
            win(5, r"C:\Chrome\chrome.exe"),
            win(9, r"C:\x\alpha.exe"),
        ];
        let s = st.compute(&pins(), &w, 0);
        assert_eq!(s[0].hwnds, [2]);
        assert_eq!(s[1].hwnds, [7, 5]);
        assert_eq!(s[2].hwnds, [9]);
        assert_eq!(s[1].count, s[1].hwnds.len());
    }

    #[test]
    fn pick_window_pertama_bila_tidak_ada_yang_di_depan() {
        assert_eq!(pick_window(&[7, 5, 9], 100), Some(7));
        assert_eq!(pick_window(&[7, 5, 9], 0), Some(7));
        assert_eq!(pick_window(&[], 0), None);
    }

    #[test]
    fn pick_window_berganti_melingkar_menurut_urutan_hwnd() {
        // Urutan z berubah tiap fokus pindah, siklus tetap 5 -> 7 -> 9 -> 5.
        assert_eq!(pick_window(&[7, 5, 9], 5), Some(7));
        assert_eq!(pick_window(&[5, 7, 9], 7), Some(9));
        assert_eq!(pick_window(&[9, 5, 7], 9), Some(5));
        // Satu jendela: tetap jendela itu.
        assert_eq!(pick_window(&[4], 4), Some(4));
    }

    #[test]
    fn klik_membuka_pin_yang_belum_berjalan_dan_mengaktifkan_yang_berjalan() {
        let mut st = DockState::default();
        let s = st.compute(&pins(), &[win(3, r"C:\x\alpha.exe")], 0);
        // Pin Chrome belum berjalan: buka pin ke-1.
        assert_eq!(click_action(&s[1], 0), ClickAction::Launch(1));
        // Aplikasi lain yang berjalan: aktifkan jendelanya.
        assert_eq!(click_action(&s[2], 0), ClickAction::Activate(3));
        // Non-pin tanpa jendela (sudah tutup antara render dan klik): tidak ada aksi.
        let kosong = Slot {
            pin: None,
            name: "x".into(),
            target: String::new(),
            count: 0,
            active: false,
            hwnds: Vec::new(),
        };
        assert_eq!(click_action(&kosong, 0), ClickAction::Nothing);
    }

    #[test]
    fn klik_ulang_meminimalkan_hanya_bila_satu_jendela_di_depan() {
        let mut st = DockState::default();
        let w = [
            win(3, r"C:\x\alpha.exe"),
            win(4, r"C:\x\beta.exe"),
            win(5, r"C:\x\beta.exe"),
        ];
        let s = st.compute(&pins(), &w, 3);
        assert_eq!(click_action(&s[2], 3), ClickAction::Minimize(3));
        assert_eq!(click_action(&s[2], 4), ClickAction::Activate(3));
        // Dua jendela: tetap berganti melingkar (D36).
        assert_eq!(click_action(&s[3], 4), ClickAction::Activate(5));
    }

    #[test]
    fn cache_pin_cocok_hanya_bila_nama_target_dan_urutan_sama() {
        let raw = |n: &str, p: &str| AppRaw {
            name: n.into(),
            path: p.into(),
            width: 0,
            height: 0,
            rgba: Vec::new(),
        };
        let p = pins();
        let ok = vec![
            raw("File Explorer", "explorer.exe"),
            raw("Chrome", r"C:\Chrome\chrome.exe"),
        ];
        assert!(pins_match_cache(&ok, &p));
        assert!(!pins_match_cache(&ok[..1], &p));
        assert!(!pins_match_cache(&[], &p));
        let tertukar = [
            raw("Chrome", r"C:\Chrome\chrome.exe"),
            raw("File Explorer", "explorer.exe"),
        ];
        assert!(!pins_match_cache(&tertukar, &p));
    }

    #[test]
    fn resolve_target_mencari_di_folder_dan_mencoba_exe() {
        let dir = std::env::temp_dir().join(format!("mashell-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("alat.exe");
        std::fs::write(&file, b"x").unwrap();
        let dirs = vec![PathBuf::from("/tidak/ada"), dir.clone()];
        assert_eq!(resolve_target("alat.exe", &dirs), Some(file.clone()));
        assert_eq!(resolve_target("\"alat\"", &dirs), Some(file.clone()));
        assert_eq!(resolve_target("lain.exe", &dirs), None);
        assert_eq!(resolve_target("", &dirs), None);
        let full = file.to_string_lossy().into_owned();
        assert_eq!(resolve_target(&full, &[]), Some(file));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn deteksi_judul_recycle_bin() {
        assert!(is_recycle_bin_title("Recycle Bin"));
        assert!(is_recycle_bin_title("  recycle bin  "));
        assert!(is_recycle_bin_title("Keranjang Sampah"));
        assert!(!is_recycle_bin_title("Documents"));
        assert!(!is_recycle_bin_title("Recycle Bin - Notes"));
    }

    #[test]
    fn should_hide_dock_semua_mode() {
        let dock = ScreenRect {
            left: 500,
            top: 1000,
            right: 900,
            bottom: 1072,
        };
        let overlap = ScreenRect {
            left: 400,
            top: 200,
            right: 1000,
            bottom: 1050,
        };
        let apart = ScreenRect {
            left: 0,
            top: 0,
            right: 400,
            bottom: 500,
        };
        assert!(!should_hide_dock(
            DockMode::Always,
            dock,
            &[overlap],
            true,
            false
        ));
        assert!(should_hide_dock(
            DockMode::AutoHide,
            dock,
            &[],
            false,
            false
        ));
        assert!(!should_hide_dock(DockMode::AutoHide, dock, &[], true, true));
        assert!(!should_hide_dock(
            DockMode::Intellihide,
            dock,
            &[apart],
            false,
            false
        ));
        assert!(should_hide_dock(
            DockMode::Intellihide,
            dock,
            &[overlap],
            false,
            false
        ));
        assert!(should_hide_dock(
            DockMode::Intellihide,
            dock,
            &[],
            true,
            false
        ));
        assert!(!should_hide_dock(
            DockMode::Intellihide,
            dock,
            &[overlap],
            true,
            true
        ));
    }

    #[test]
    fn recycle_bin_dipisahkan_dari_file_explorer() {
        let w = [
            win_aumid(1, "Documents", r"C:\Windows\explorer.exe", ""),
            win_aumid(2, "Recycle Bin", r"C:\Windows\explorer.exe", ""),
        ];
        let (others, bins) = partition_recycle_bin(&w);
        assert_eq!(others.len(), 1);
        assert_eq!(others[0].hwnd, 1);
        assert_eq!(bins, vec![2]);
    }

    #[test]
    fn pwa_dipisah_dari_browser_dan_pwa_sama_tetap_digabung() {
        let mut st = DockState::default();
        let w = [
            win_aumid(
                1,
                "New Tab - Google Chrome",
                r"C:\Chrome\chrome.exe",
                "Chrome",
            ),
            win_aumid(2, "Docs - Google Chrome", r"C:\Chrome\chrome.exe", "Chrome"),
            win_aumid(3, "App A", r"C:\Chrome\chrome.exe", "Chrome._crx_aaa"),
            win_aumid(4, "App A (2)", r"C:\Chrome\chrome.exe", "chrome._crx_aaa"),
            win_aumid(5, "App B", r"C:\Chrome\chrome.exe", "Chrome._crx_bbb"),
        ];
        let s = st.compute(&pins(), &w, 5);
        // Pin 0: File Explorer, Pin 1: Chrome (2 jendela biasa), lalu App A (2) dan App B (1).
        assert_eq!(s.len(), 4);
        assert_eq!(
            (s[1].name.as_str(), s[1].count, s[1].active),
            ("Chrome", 2, false)
        );
        assert_eq!(
            (s[2].name.as_str(), s[2].count, s[2].active),
            ("App A", 2, false)
        );
        assert_eq!(s[2].target, r#""C:\Chrome\chrome.exe" --app-id=aaa"#);
        assert_eq!(
            (s[3].name.as_str(), s[3].count, s[3].active),
            ("App B", 1, true)
        );
        assert_eq!(s[3].target, r#""C:\Chrome\chrome.exe" --app-id=bbb"#);
    }
}
