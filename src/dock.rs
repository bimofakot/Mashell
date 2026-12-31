//! Dock: pil ikon di bawah tengah layar. Ikon pin dibaca dari `pins.cache` (dibuat proses anak),
//! jendela terbuka dipantau lewat `windows_watch` dengan debounce, susunan ikon dari `dock_model`.
//! Klik ikon: buka pin yang belum berjalan, aktifkan jendela, klik berulang berganti jendela (`dock_model::click_action`).
//! Ikon Recycle Bin di ujung kanan (kosong/isi, klik membuka folder).

use crate::appcache;
use crate::config::{self, DockMode, Pin};
use crate::dock_model::{
    ClickAction, DockState, ScreenRect, Slot, click_action, cursor_in_dock_zone,
    partition_recycle_bin, pins_match_cache, should_hide_dock,
};
use crate::handle::hwnd_of;
use crate::log;
use crate::win;
use crate::{Dock, DockItem};
use slint::{
    ComponentHandle, Image, LogicalSize, Model, ModelRc, PhysicalPosition, Rgba8Pixel,
    SharedPixelBuffer, Timer, TimerMode, VecModel,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

// Ukuran dalam piksel logis, harus sama dengan ui/dock.slint.
const CELL_W: f32 = 44.0;
const SPACING: f32 = 4.0;
const PAD_X: f32 = 8.0;
const DOCK_H: f32 = 56.0;
const MEDIA_W: f32 = 196.0;
/// Jarak pil dari tepi bawah layar.
const MARGIN_BOTTOM: f32 = 8.0;
/// Rentetan peristiwa jendela digabung jadi satu pembaruan. Peristiwa pertama menjadwalkan pembaruan
/// sekian milidetik kemudian, peristiwa berikutnya di rentang itu tidak menjadwalkan lagi, jadi
/// pembaruan tidak tertunda terus walau ada jendela yang sering berganti judul.
const DEBOUNCE: Duration = Duration::from_millis(120);
/// Polling cadangan lambat untuk Recycle Bin (pemberitahuan realtime lewat `SHChangeNotifyRegister`).
const BIN_POLL_BACKUP: Duration = Duration::from_secs(60);
/// Jarak tepi bawah layar (piksel fisik) untuk memunculkan kembali dock yang sedang tersembunyi.
const EDGE_TRIGGER_PX: i32 = 4;
/// Jeda sebelum menyembunyikan dock setelah kursor meninggalkan area dock (mencegah sembunyi terlalu agresif).
const HIDE_DELAY: Duration = Duration::from_millis(600);
/// Interval cek kursor di tepi bawah layar saat auto-hide / intellihide aktif.
const EDGE_POLL: Duration = Duration::from_millis(120);
/// Folder Recycle Bin untuk ShellExecute.
const BIN_FOLDER: &str = "shell:RecycleBinFolder";

struct Controller {
    ui: Dock,
    pins: RefCell<Vec<Pin>>,
    /// Ikon dari `pins.cache`, dipetakan berdasarkan target (huruf kecil).
    pin_icons: RefCell<Vec<(String, Image)>>,
    /// Data fallback dari `apps.cache` milik launcher: `(nama huruf kecil, path .lnk, ikon)`.
    app_entries: RefCell<Vec<(String, String, Image)>>,
    state: RefCell<DockState>,
    last: RefCell<Vec<Slot>>,
    /// HWND jendela Recycle Bin yang sedang terbuka (dipisah dari File Explorer, Q20 / D48).
    bin_hwnds: RefCell<Vec<isize>>,
    /// Apakah salah satu jendela Recycle Bin sedang di latar depan.
    bin_active: Cell<bool>,
    model: Rc<VecModel<DockItem>>,
    refresh_timer: Timer,
    pending: Cell<bool>,
    setup_timer: Timer,
    /// Recycle Bin ada isinya (terakhir ditanyakan).
    bin_full: Cell<bool>,
    bin_timer: Timer,
    /// Mode visibilitas dock (D47 / Q19).
    dock_mode: DockMode,
    /// Posisi dock normal di layar (piksel fisik) untuk deteksi tumpang tindih intellihide.
    dock_rect: Cell<ScreenRect>,
    /// Apakah dock saat ini disembunyikan.
    dock_hidden: Cell<bool>,
    /// Waktu kursor terakhir kali keluar dari area dock (untuk hysteresis sebelum sembunyi).
    leave_at: Cell<Option<Instant>>,
    /// Timer ringan cek kursor tepi bawah layar saat dock bisa bersembunyi.
    edge_timer: Timer,
}

thread_local! {
    static CTRL: RefCell<Option<Rc<Controller>>> = const { RefCell::new(None) };
}

fn current() -> Option<Rc<Controller>> {
    CTRL.with(|c| c.borrow().clone())
}

/// Apakah `pins.cache` perlu dibuat ulang karena daftar pin di config berubah atau belum ada.
pub fn cache_outdated(pins: &[Pin]) -> bool {
    !pins_match_cache(&appcache::read_pins(), pins)
}

/// Buat dock, tampilkan, dan mulai memantau jendela. Harus dipanggil di UI thread.
pub fn init(pins: Vec<Pin>) -> Result<(), slint::PlatformError> {
    let ui = Dock::new()?;
    let model = Rc::new(VecModel::<DockItem>::default());
    ui.set_items(ModelRc::from(model.clone()));
    let dock_mode = config::load_dock_mode();
    let c = Rc::new(Controller {
        ui,
        pins: RefCell::new(pins),
        pin_icons: RefCell::new(Vec::new()),
        app_entries: RefCell::new(Vec::new()),
        state: RefCell::new(DockState::default()),
        last: RefCell::new(Vec::new()),
        bin_hwnds: RefCell::new(Vec::new()),
        bin_active: Cell::new(false),
        model,
        refresh_timer: Timer::default(),
        pending: Cell::new(false),
        setup_timer: Timer::default(),
        bin_full: Cell::new(false),
        bin_timer: Timer::default(),
        dock_mode,
        dock_rect: Cell::new(ScreenRect::default()),
        dock_hidden: Cell::new(false),
        leave_at: Cell::new(None),
        edge_timer: Timer::default(),
    });
    c.ui.on_item_clicked(|i| {
        if let Some(c) = current() {
            c.clicked(usize::try_from(i).unwrap_or(usize::MAX));
        }
    });
    c.ui.on_item_right_clicked(|i| {
        if let Some(c) = current() {
            c.right_clicked(usize::try_from(i).unwrap_or(usize::MAX));
        }
    });
    c.ui.on_media_prev_clicked(win::media::previous);
    c.ui.on_media_play_pause_clicked(win::media::play_pause);
    c.ui.on_media_next_clicked(win::media::next);
    win::media::start(|state| {
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(c) = current() {
                let was_active = c.ui.get_media_active();
                c.ui.set_media_active(state.active);
                c.ui.set_media_playing(state.playing);
                c.ui.set_media_title(state.title.into());
                c.ui.set_media_artist(state.artist.into());
                if was_active != state.active {
                    c.place();
                }
            }
        });
    });
    c.load_icons();
    c.refresh();
    c.refresh_bin();
    c.bin_timer.start(TimerMode::Repeated, BIN_POLL_BACKUP, || {
        if let Some(c) = current() {
            c.refresh_bin();
        }
    });
    let bin_watch_ok = win::shell::start_recycle_bin_watch(|| {
        let _ = slint::invoke_from_event_loop(|| {
            if let Some(c) = current() {
                c.refresh_bin();
            }
        });
    });
    if dock_mode != DockMode::Always {
        c.edge_timer.start(TimerMode::Repeated, EDGE_POLL, || {
            if let Some(c) = current() {
                c.update_visibility();
            }
        });
    }
    c.place();
    c.ui.show()?;
    c.finish_window_setup();
    CTRL.with(|slot| *slot.borrow_mut() = Some(c.clone()));

    let hooks = win::windows_watch::start(|| {
        if let Some(c) = current() {
            c.schedule();
        }
    });
    log::info(&format!(
        "dock tampil (mode={dock_mode:?}), hook jendela: {hooks}, pantau Recycle Bin realtime: {bin_watch_ok}"
    ));
    Ok(())
}

/// Baca ulang `pins.cache` (setelah proses anak selesai) dan gambar ulang ikon.
pub fn reload_icons() {
    if let Some(c) = current() {
        c.load_icons();
        let slots = c.last.borrow().clone();
        c.apply(&slots);
    }
}

/// Posisikan ulang dock sesuai ukuran layar dan DPI terbaru.
pub fn reposition() {
    if let Some(c) = current() {
        c.place();
    }
}

/// Segarkan daftar jendela dock segera (mis. setelah bangun dari sleep).
pub fn refresh_now() {
    if let Some(c) = current() {
        c.schedule();
    }
}

/// Lepas hook jendela, pemantau Recycle Bin, dan SMTC media. Dipanggil sekali setelah event loop selesai.
pub fn shutdown() {
    win::media::stop();
    win::shell::stop_recycle_bin_watch();
    win::windows_watch::stop();
}

fn to_image(a: &appcache::AppRaw) -> Option<Image> {
    let expected = (a.width as usize)
        .checked_mul(a.height as usize)?
        .checked_mul(4)?;
    if a.width == 0 || a.rgba.len() != expected {
        return None;
    }
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(a.width, a.height);
    let bytes = buf.make_mut_bytes();
    bytes.copy_from_slice(&a.rgba);
    appcache::clamp_premultiplied(bytes);
    Some(Image::from_rgba8_premultiplied(buf))
}

impl Controller {
    fn load_icons(&self) {
        let pin_icons = appcache::read_pins()
            .into_iter()
            .filter_map(|a| {
                let img = to_image(&a)?;
                Some((a.path.to_ascii_lowercase(), img))
            })
            .collect();
        let app_entries = appcache::read()
            .into_iter()
            .filter_map(|a| {
                let img = to_image(&a)?;
                Some((a.name.trim().to_ascii_lowercase(), a.path, img))
            })
            .collect();
        *self.pin_icons.borrow_mut() = pin_icons;
        *self.app_entries.borrow_mut() = app_entries;
    }

    fn find_icon(&self, slot: &Slot) -> Option<Image> {
        let target_key = slot.target.to_ascii_lowercase();
        if !target_key.is_empty()
            && let Some((_, img)) = self
                .pin_icons
                .borrow()
                .iter()
                .find(|(p, _)| *p == target_key)
        {
            return Some(img.clone());
        }
        let name_key = slot.name.trim().to_ascii_lowercase();
        if !name_key.is_empty() {
            let apps = self.app_entries.borrow();
            if let Some((_, _, img)) = apps.iter().find(|(n, _, _)| *n == name_key) {
                return Some(img.clone());
            }
            if let Some((_, _, img)) = apps
                .iter()
                .find(|(n, _, _)| n.starts_with(&name_key) || name_key.starts_with(n.as_str()))
            {
                return Some(img.clone());
            }
        }
        None
    }

    /// Cari target peluncuran terbaik. Untuk PWA Chromium (id di AUMID terpotong Windows jadi <32 char),
    /// utamakan shortcut `.lnk` dari `apps.cache` yang memuat `--app-id` lengkap.
    fn resolve_launch_target(&self, slot: &Slot) -> String {
        if slot.target.contains("--app-id=") {
            let name_key = slot.name.trim().to_ascii_lowercase();
            let apps = self.app_entries.borrow();
            if let Some((_, path, _)) = apps.iter().find(|(n, _, _)| *n == name_key) {
                return path.clone();
            }
            if let Some((_, path, _)) = apps
                .iter()
                .find(|(n, _, _)| n.starts_with(&name_key) || name_key.starts_with(n.as_str()))
            {
                return path.clone();
            }
        }
        slot.target.clone()
    }

    /// Jadwalkan pembaruan (debounce). Dipanggil dari callback hook, harus murah.
    fn schedule(self: &Rc<Self>) {
        if self.pending.replace(true) {
            return;
        }
        let c = self.clone();
        self.refresh_timer
            .start(TimerMode::SingleShot, DEBOUNCE, move || c.refresh());
    }

    fn refresh(&self) {
        self.pending.set(false);
        let windows = win::windows_watch::list_windows();
        let fg = win::windows_watch::foreground();
        let (non_bin, bin_hwnds) = partition_recycle_bin(&windows);
        let bin_active = bin_hwnds.contains(&fg);
        let slots = self
            .state
            .borrow_mut()
            .compute(&self.pins.borrow(), &non_bin, fg);
        let bin_changed =
            *self.bin_hwnds.borrow() != bin_hwnds || self.bin_active.get() != bin_active;
        if *self.last.borrow() != slots || bin_changed {
            *self.bin_hwnds.borrow_mut() = bin_hwnds;
            self.bin_active.set(bin_active);
            self.apply(&slots);
            *self.last.borrow_mut() = slots;
        }
        self.update_visibility_with(&non_bin, fg);
    }

    fn update_visibility(&self) {
        let windows = win::windows_watch::list_windows();
        let fg = win::windows_watch::foreground();
        self.update_visibility_with(&windows, fg);
    }

    fn update_visibility_with(&self, windows: &[win::windows_watch::AppWindow], fg: isize) {
        if self.dock_mode == DockMode::Always {
            return;
        }
        let Some(h) = hwnd_of(self.ui.window()) else {
            return;
        };
        let (sw, sh) = win::window::screen_size();
        let rect = self.dock_rect.get();
        let currently_visible = !self.dock_hidden.get();
        let cursor_in_zone = win::window::cursor_pos().is_some_and(|pt| {
            cursor_in_dock_zone(pt, rect, sh, EDGE_TRIGGER_PX, currently_visible)
        });
        let fullscreen = fg != 0
            && fg != h
            && !win::window::is_desktop_or_shell(fg)
            && win::window::window_rect(fg)
                .is_some_and(|(l, t, r, b)| l <= 0 && t <= 0 && r >= sw && b >= sh);
        let win_rects: Vec<ScreenRect> = windows
            .iter()
            .filter_map(|w| {
                win::window::window_rect(w.hwnd).map(|(left, top, right, bottom)| ScreenRect {
                    left,
                    top,
                    right,
                    bottom,
                })
            })
            .collect();
        let want_hide =
            should_hide_dock(self.dock_mode, rect, &win_rects, fullscreen, cursor_in_zone);
        let hide = if want_hide && currently_visible {
            match self.leave_at.get() {
                Some(t) if t.elapsed() >= HIDE_DELAY => true,
                Some(_) => false,
                None => {
                    self.leave_at.set(Some(Instant::now()));
                    false
                }
            }
        } else {
            self.leave_at.set(None);
            want_hide
        };
        if self.dock_hidden.replace(hide) != hide {
            win::window::set_visible(h, !hide);
            if !hide {
                win::window::set_tool_window(h, true);
            }
        }
    }

    fn save_and_refresh(&self) {
        if let Err(e) = config::save_dock_pins(&self.pins.borrow()) {
            log::warn(&format!("gagal menyimpan pins.toml: {e}"));
        }
        self.load_icons();
        // Paksa pembaruan ulang walau slot tampak sama.
        let windows = win::windows_watch::list_windows();
        let fg = win::windows_watch::foreground();
        let slots = self
            .state
            .borrow_mut()
            .compute(&self.pins.borrow(), &windows, fg);
        self.apply(&slots);
        *self.last.borrow_mut() = slots;
    }

    /// Tanyakan isi Recycle Bin, gambar ulang bila berubah.
    fn refresh_bin(&self) {
        let full = win::shell::recycle_bin_items().is_some_and(|n| n > 0);
        if self.bin_full.replace(full) != full {
            let slots = self.last.borrow();
            self.apply(&slots);
        }
    }

    /// Klik ikon ke-`idx`. Indeks setelah slot terakhir adalah Recycle Bin.
    fn clicked(&self, idx: usize) {
        let action = {
            let last = self.last.borrow();
            match last.get(idx) {
                Some(slot) => click_action(slot, win::windows_watch::foreground()),
                None => {
                    let fg = win::windows_watch::foreground();
                    let bin_hwnds = self.bin_hwnds.borrow().clone();
                    if !bin_hwnds.is_empty() {
                        let bin_slot = Slot {
                            pin: None,
                            name: "Recycle Bin".into(),
                            target: BIN_FOLDER.into(),
                            count: bin_hwnds.len(),
                            active: bin_hwnds.contains(&fg),
                            hwnds: bin_hwnds,
                        };
                        match click_action(&bin_slot, fg) {
                            ClickAction::Activate(h) => win::windows_watch::activate(h),
                            ClickAction::Minimize(h) => win::windows_watch::minimize(h),
                            _ => {}
                        }
                    } else if let Err(code) = win::shell::open(BIN_FOLDER) {
                        log::warn(&format!("Recycle Bin gagal dibuka (kode {code})"));
                    }
                    return;
                }
            }
        };
        match action {
            ClickAction::Launch(i) => {
                if let Some(pin) = self.pins.borrow().get(i).cloned()
                    && let Err(code) = win::shell::open(&pin.target)
                {
                    log::warn(&format!(
                        "gagal membuka {} ({}): kode ShellExecuteW {code}",
                        pin.name, pin.target
                    ));
                }
            }
            ClickAction::Activate(h) => win::windows_watch::activate(h),
            ClickAction::Minimize(h) => win::windows_watch::minimize(h),
            ClickAction::Nothing => {}
        }
    }

    /// Klik kanan ikon ke-`idx`. Menampilkan menu popup native Windows di posisi kursor.
    fn right_clicked(&self, idx: usize) {
        const ID_OPEN: u32 = 1;
        const ID_PIN: u32 = 2;
        const ID_UNPIN: u32 = 3;
        const ID_CLOSE: u32 = 4;

        let Some(owner) = hwnd_of(self.ui.window()) else {
            return;
        };
        let slot = self.last.borrow().get(idx).cloned();
        let Some(slot) = slot else {
            // Recycle Bin
            const ID_EMPTY_BIN: u32 = 10;
            let has_items = self.bin_full.get();
            let items = [
                (ID_OPEN, "Buka Recycle Bin", true),
                (0, "", false),
                (ID_EMPTY_BIN, "Kosongkan Recycle Bin", has_items),
            ];
            match win::shell::show_popup_menu(owner, &items) {
                Some(ID_OPEN) => {
                    if let Err(code) = win::shell::open(BIN_FOLDER) {
                        log::warn(&format!("Recycle Bin gagal dibuka (kode {code})"));
                    }
                }
                Some(ID_EMPTY_BIN) => {
                    win::shell::empty_recycle_bin(owner);
                    self.refresh_bin();
                }
                _ => {}
            }
            return;
        };

        let mut items: Vec<(u32, &str, bool)> = Vec::new();
        if !slot.target.is_empty() {
            items.push((ID_OPEN, "Buka jendela baru", true));
        }
        if slot.pin.is_some() {
            items.push((ID_UNPIN, "Unpin dari dock", true));
        } else if !slot.target.is_empty() {
            items.push((ID_PIN, "Pin ke dock", true));
        }
        if !slot.hwnds.is_empty() {
            if !items.is_empty() {
                items.push((0, "", false));
            }
            let close_label = if slot.hwnds.len() > 1 {
                "Tutup semua jendela"
            } else {
                "Tutup jendela"
            };
            items.push((ID_CLOSE, close_label, true));
        }
        if items.is_empty() {
            return;
        }

        match win::shell::show_popup_menu(owner, &items) {
            Some(ID_OPEN) => {
                let launch = self.resolve_launch_target(&slot);
                log::info(&format!("menu dock membuka {} ({launch})", slot.name));
                if let Err(code) = win::shell::open(&launch) {
                    log::warn(&format!(
                        "gagal membuka {} ({launch}): kode ShellExecuteW {code}",
                        slot.name
                    ));
                }
            }
            Some(ID_PIN) => {
                let target = self.resolve_launch_target(&slot);
                self.pins.borrow_mut().push(Pin {
                    name: slot.name,
                    target,
                });
                self.save_and_refresh();
            }
            Some(ID_UNPIN) => {
                if let Some(i) = slot.pin {
                    let mut pins = self.pins.borrow_mut();
                    if i < pins.len() {
                        pins.remove(i);
                    }
                    drop(pins);
                    self.save_and_refresh();
                }
            }
            Some(ID_CLOSE) => {
                for h in slot.hwnds {
                    win::windows_watch::close_window(h);
                }
            }
            _ => {}
        }
    }

    fn apply(&self, slots: &[Slot]) {
        let items: Vec<DockItem> = slots
            .iter()
            .map(|s| {
                let icon = self.find_icon(s);
                DockItem {
                    name: s.name.as_str().into(),
                    has_icon: icon.is_some(),
                    icon: icon.unwrap_or_default(),
                    letter: s
                        .name
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().collect::<String>())
                        .unwrap_or_default()
                        .into(),
                    count: i32::try_from(s.count).unwrap_or(i32::MAX),
                    running: s.count > 0,
                    active: s.active,
                    is_bin: false,
                    bin_full: false,
                }
            })
            .collect();
        let mut items = items;
        let bin_count = self.bin_hwnds.borrow().len();
        items.push(DockItem {
            name: "Recycle Bin".into(),
            has_icon: false,
            icon: Image::default(),
            letter: "".into(),
            count: i32::try_from(bin_count).unwrap_or(i32::MAX),
            running: bin_count > 0,
            active: self.bin_active.get(),
            is_bin: true,
            bin_full: self.bin_full.get(),
        });
        let n = items.len();
        self.model.set_vec(items);
        self.place_for(n);
    }

    fn place(&self) {
        self.place_for(self.model.row_count());
    }

    /// Atur ukuran pil menurut jumlah ikon dan taruh di bawah tengah layar.
    fn place_for(&self, n: usize) {
        let n_f = n.max(1) as f32;
        let media_w = if self.ui.get_media_active() {
            MEDIA_W
        } else {
            0.0
        };
        let w = 2.0 * PAD_X + n_f * CELL_W + (n_f - 1.0) * SPACING + media_w;
        let win = self.ui.window();
        let scale = win.scale_factor();
        win.set_size(LogicalSize::new(w, DOCK_H));
        let (sw, sh) = win::window::screen_size();
        let pw = (w * scale).round() as i32;
        let ph = (DOCK_H * scale).round() as i32;
        let margin = (MARGIN_BOTTOM * scale).round() as i32;
        let x = (sw - pw) / 2;
        let y = sh - ph - margin;
        self.dock_rect.set(ScreenRect {
            left: x,
            top: y,
            right: x + pw,
            bottom: y + ph,
        });
        win.set_position(PhysicalPosition::new(x, y));
    }

    /// HWND baru ada setelah jendela asli dibuat. Cari berulang (maksimal ~3 detik), lalu sembunyikan
    /// dari taskbar/Alt+Tab dan cegah merebut fokus. Posisi diatur ulang karena skala DPI baru pasti.
    fn finish_window_setup(self: &Rc<Self>) {
        let c = self.clone();
        let attempts = Cell::new(0u32);
        self.setup_timer
            .start(TimerMode::Repeated, Duration::from_millis(30), move || {
                attempts.set(attempts.get() + 1);
                let Some(h) = hwnd_of(c.ui.window()) else {
                    if attempts.get() > 100 {
                        log::warn("HWND dock tidak ditemukan");
                        c.setup_timer.stop();
                    }
                    return;
                };
                c.setup_timer.stop();
                win::window::set_tool_window(h, true);
                c.place();
            });
    }
}
