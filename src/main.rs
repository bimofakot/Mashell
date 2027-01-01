//! Mashell: bar atas (appbar) dan launcher.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appcache;
mod config;
mod dock;
mod dock_model;
mod handle;
mod launcher;
mod log;
mod settings;
mod update;
mod win;

slint::include_modules!();

use handle::hwnd_of;
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// Tinggi bar dalam piksel logis (dikali skala DPI saat didaftarkan).
const BAR_HEIGHT: f32 = 32.0;

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn quit() {
    let _ = slint::quit_event_loop();
}

fn open_or_log(target: &str) {
    if let Err(code) = win::shell::open(target) {
        log::warn(&format!("gagal membuka (kode {code}): {target}"));
    }
}

/// Pengubah teks pil pembaruan, aman dipanggil dari thread latar.
fn update_label(bar: slint::Weak<Bar>) -> impl Fn(String) + Send + 'static {
    move |text| {
        let _ = bar.upgrade_in_event_loop(move |bar| bar.set_update_text(text.into()));
    }
}

/// Mode proses anak: pindai Start Menu dan ikon pin dock, tulis kedua cache, lalu keluar.
fn build_cache() {
    let apps = win::shortcuts::scan_apps();
    match appcache::write(&apps) {
        Ok(()) => log::info(&format!("cache aplikasi ditulis: {} aplikasi", apps.len())),
        Err(e) => log::warn(&format!("gagal menulis cache aplikasi: {e}")),
    }
    let pins = win::shortcuts::pin_icons(&config::load_pins());
    match appcache::write_pins(&pins) {
        Ok(()) => log::info(&format!("cache pin dock ditulis: {} pin", pins.len())),
        Err(e) => log::warn(&format!("gagal menulis cache pin dock: {e}")),
    }
}

/// Segarkan cache lewat proses anak bila cache aplikasi sudah tua (6 jam) atau daftar pin di config
/// berbeda dari `pins.cache`. Proses anak yang menanggung beban RAM pemindaian ikon dan langsung
/// keluar. Hasilnya dibaca ulang oleh launcher dan dock.
fn refresh_caches_if_needed(pins: &[config::Pin]) {
    if !appcache::is_stale(Duration::from_secs(6 * 3600)) && !dock::cache_outdated(pins) {
        return;
    }
    std::thread::spawn(|| {
        let Some(mut child) = win::shell::spawn_self_hidden("--build-cache") else {
            log::warn("proses pemindai ikon gagal dijalankan");
            return;
        };
        let _ = child.wait();
        let _ = slint::invoke_from_event_loop(|| {
            launcher::reload();
            dock::reload_icons();
        });
    });
}

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().any(|a| a == "--build-cache") {
        build_cache();
        return Ok(());
    }
    if std::env::args().any(|a| a == "--quit") {
        // Minta instance yang berjalan keluar dengan rapi (appbar dilepas).
        if !win::instance::request_quit(Duration::from_secs(5)) {
            log::warn("--quit: instance lain belum keluar dalam 5 detik");
            std::process::exit(1);
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--restore-taskbar") {
        win::taskbar::force_restore();
        return Ok(());
    }
    if let Some(pos) = std::env::args().position(|a| a == "--autostart")
        && let Some(val) = std::env::args().nth(pos + 1)
    {
        let enable = matches!(val.as_str(), "on" | "true" | "1");
        if let Err(e) = win::autostart::set_enabled(enable) {
            log::warn(&format!("--autostart gagal: {e}"));
            std::process::exit(1);
        }
        let _ = config::save_autostart(enable);
        return Ok(());
    }
    if std::env::args().any(|a| a == "--debug-windows") {
        // Mode uji potongan 2 dock: hasilnya ada di mashell.log.
        win::windows_watch::run_diagnostic(30);
        return Ok(());
    }
    // Sisa pembaruan dibersihkan setelah versi ini berjalan normal beberapa saat.
    update::cleanup_later();
    // Bila ada instance Mashell yang sedang berjalan, minta keluar rapi dulu (melepas appbar)
    // agar tidak terjadi appbar ganda saat menjalankan ulang dari cargo run / release / shortcut.
    if !win::instance::request_quit(Duration::from_secs(5)) {
        log::warn("instance Mashell lama belum keluar dalam 5 detik, tetap melanjutkan");
    }
    // Apapun yang terjadi, jangan tinggalkan ruang layar yang "hilang" atau taskbar tersembunyi.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        win::taskbar::restore();
        win::appbar::unregister();
        log::warn(&format!("panic: {info}"));
        default_hook(info);
    }));

    log::info(&format!("Mashell v{} mulai", env!("CARGO_PKG_VERSION")));
    let bar = Bar::new()?;
    bar.global::<Theme>().set_mode(config::load_theme().into());
    if config::load_hide_taskbar() {
        win::taskbar::hide();
    }
    let user = win::sysinfo::user_name();
    let initial: String = user
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    let avatar =
        win::sysinfo::user_avatar_path().and_then(|p| slint::Image::load_from_path(&p).ok());
    bar.set_user_name(user.clone().into());
    bar.set_user_initial(initial.into());
    if let Some(ref img) = avatar {
        bar.set_user_avatar(img.clone());
        bar.set_has_user_avatar(true);
    }

    bar.on_apps_clicked(launcher::toggle);
    let profile_hwnd = Rc::new(Cell::new(0isize));
    {
        let h = profile_hwnd.clone();
        bar.on_tray_clicked(move || show_tray_menu(h.get()));
    }
    {
        let h = profile_hwnd.clone();
        bar.on_wifi_clicked(move || show_wifi_flyout(h.get()));
    }
    {
        let h = profile_hwnd.clone();
        bar.on_volume_clicked(move || show_volume_flyout(h.get()));
    }
    {
        let h = profile_hwnd.clone();
        bar.on_notify_clicked(move || show_notify_flyout(h.get()));
    }
    {
        let h = profile_hwnd.clone();
        bar.on_settings_clicked(move || show_quick_settings_flyout(h.get()));
    }
    {
        let profile_hwnd = profile_hwnd.clone();
        bar.on_profile_clicked(move || show_profile_menu(profile_hwnd.get()));
    }
    let weak = bar.as_weak();
    bar.on_update_clicked(move || {
        if update::on_click(update_label(weak.clone())) {
            quit();
        }
    });
    {
        let weak_for_settings = bar.as_weak();
        settings::set_update_label_handler(move |text| {
            let _ = weak_for_settings
                .upgrade_in_event_loop(move |bar| bar.set_update_text(text.into()));
        });
    }
    if config::load_check_updates() {
        update::start_background(update_label(bar.as_weak()));
    }
    // `mashell --quit` dan installer (D43), serta WM_CLOSE: keluar lewat jalur normal.
    win::instance::listen(|| {
        let _ = slint::invoke_from_event_loop(quit);
    });
    bar.window().on_close_requested(|| {
        quit();
        slint::CloseRequestResponse::HideWindow
    });

    launcher::init(&user, avatar.as_ref())?;
    let pins = config::load_pins();
    dock::init(pins.clone())?;
    refresh_caches_if_needed(&pins);
    win::hotkey::spawn(|action| match action {
        win::hotkey::Action::Quit => quit(),
        win::hotkey::Action::ToggleLauncher => launcher::toggle_from_any_thread(),
    });

    // Jam, CPU, RAM: satu timer 1 detik. Wi-Fi dicek tiap 5 detik.
    let mut cpu = win::sysinfo::CpuSampler::new();
    let mut wifi_tick = 0u32;
    let weak = bar.as_weak();
    let stats_timer = Timer::default();
    let mut tick = move || {
        let Some(bar) = weak.upgrade() else { return };
        if let Some(p) = cpu.sample() {
            bar.set_cpu_text(format!("CPU {p:.0}%").into());
        }
        if let Some((used, total)) = win::sysinfo::ram_gb() {
            bar.set_ram_text(format!("{used:.0}GB / {total:.0}GB").into());
        }
        if wifi_tick % 5 == 0 {
            bar.set_wifi_bars(win::sysinfo::wifi_signal_bars());
        }
        let (vol_level, vol_muted) = win::sysinfo::volume_state();
        bar.set_volume_level(vol_level);
        bar.set_volume_muted(vol_muted);
        wifi_tick = wifi_tick.wrapping_add(1);
        let c = win::sysinfo::local_clock();
        let day = DAYS[usize::from(c.day_of_week) % 7];
        let month = MONTHS[usize::from(c.month.max(1) - 1) % 12];
        bar.set_time_text(format!("{day} {} {month}, {:02}:{:02}", c.day, c.hour, c.minute).into());
    };
    tick();
    stats_timer.start(TimerMode::Repeated, Duration::from_secs(1), tick);

    // Sembunyikan topbar saat ada aplikasi layar penuh di latar depan.
    let bar_hwnd = profile_hwnd;
    let bar_hidden = Rc::new(Cell::new(false));
    let fs_timer = Timer::default();
    {
        let bar_hwnd = bar_hwnd.clone();
        let bar_hidden = bar_hidden.clone();
        fs_timer.start(TimerMode::Repeated, Duration::from_millis(300), move || {
            let h = bar_hwnd.get();
            if h == 0 {
                return;
            }
            let fg = win::windows_watch::foreground();
            let (sw, sh) = win::window::screen_size();
            let is_fs = fg != 0
                && fg != h
                && !win::window::is_desktop_or_shell(fg)
                && win::window::window_rect(fg)
                    .is_some_and(|(l, t, r, b)| l <= 0 && t <= 0 && r >= sw && b >= sh);
            if bar_hidden.replace(is_fs) != is_fs {
                win::window::set_visible(h, !is_fs);
                if !is_fs {
                    win::window::set_tool_window(h, true);
                }
            }
        });
    }

    // Jendela asli baru dibuat saat event loop berjalan, jadi HWND dicari berulang
    // (maksimal ~3 detik) lalu appbar didaftarkan satu kali.
    bar.show()?;
    let setup_timer = Rc::new(Timer::default());
    let attempts = Rc::new(Cell::new(0u32));
    {
        let timer_for_stop = setup_timer.clone();
        let weak = bar.as_weak();
        let bar_hwnd = bar_hwnd.clone();
        setup_timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
            let Some(bar) = weak.upgrade() else {
                timer_for_stop.stop();
                return;
            };
            attempts.set(attempts.get() + 1);
            let Some(h) = hwnd_of(bar.window()) else {
                if attempts.get() > 100 {
                    log::warn("HWND bar tidak ditemukan, appbar tidak didaftarkan");
                    timer_for_stop.stop();
                }
                return;
            };
            timer_for_stop.stop();
            bar_hwnd.set(h);
            win::window::set_tool_window(h, true);
            let height = (BAR_HEIGHT * bar.window().scale_factor()).round() as i32;
            match win::appbar::register_top(h, height) {
                Some(r) => log::info(&format!(
                    "appbar terdaftar: {}x{} di ({}, {})",
                    r.right - r.left,
                    r.bottom - r.top,
                    r.left,
                    r.top
                )),
                None => log::warn("registrasi appbar gagal"),
            }
        });
    }

    let resilience_bar_weak = bar.as_weak();
    if config::load_resilience() || config::load_hide_taskbar() {
        win::resilience::start(move |ev| {
            let weak = resilience_bar_weak.clone();
            let _ = slint::invoke_from_event_loop(move || match ev {
                win::resilience::ShellEvent::TaskbarCreated => {
                    if config::load_hide_taskbar() {
                        win::taskbar::hide();
                    }
                    if config::load_resilience()
                        && let Some(b) = weak.upgrade()
                        && let Some(h) = hwnd_of(b.window())
                    {
                        let height = (BAR_HEIGHT * b.window().scale_factor()).round() as i32;
                        let _ = win::appbar::reregister_top(h, height);
                    }
                }
                win::resilience::ShellEvent::DisplayChanged => {
                    if config::load_resilience()
                        && let Some(b) = weak.upgrade()
                        && let Some(h) = hwnd_of(b.window())
                    {
                        let height = (BAR_HEIGHT * b.window().scale_factor()).round() as i32;
                        win::appbar::reposition_top(h, height);
                    }
                    dock::reposition();
                }
                win::resilience::ShellEvent::Resume => {
                    dock::refresh_now();
                }
            });
        });
    }

    let result = slint::run_event_loop();
    win::resilience::stop();
    dock::shutdown();
    win::taskbar::restore();
    win::appbar::unregister();
    log::info("Mashell selesai");
    update::apply_if_requested();
    result
}

fn show_tray_menu(owner_hwnd: isize) {
    if owner_hwnd == 0 {
        return;
    }
    let icons = win::tray::list_icons();
    if icons.is_empty() {
        let _ = win::shell::show_popup_menu_below(
            owner_hwnd,
            &[(1, "Tidak ada ikon tray aktif", false)],
        );
        return;
    }
    let items: Vec<(u32, &str, bool)> = icons
        .iter()
        .enumerate()
        .map(|(i, it)| ((i + 1) as u32, it.label.as_str(), true))
        .collect();
    if let Some(choice) = win::shell::show_popup_menu_below(owner_hwnd, &items)
        && let Some(it) = icons.get((choice as usize).saturating_sub(1))
    {
        win::tray::activate(it, false);
    }
}

fn show_wifi_flyout(owner_hwnd: isize) {
    if owner_hwnd == 0 {
        return;
    }
    let bars = win::sysinfo::wifi_signal_bars();
    let status = if bars <= 0 {
        "Wi-Fi: Tidak terhubung".to_string()
    } else {
        format!("Wi-Fi: Sinyal {bars}/3")
    };
    const ID_AVAILABLE: u32 = 1;
    const ID_SETTINGS: u32 = 2;
    let items = [
        (0, status.as_str(), false),
        (0, "", false),
        (ID_AVAILABLE, "Jaringan tersedia...", true),
        (ID_SETTINGS, "Pengaturan Jaringan & Internet", true),
    ];
    match win::shell::show_popup_menu_below(owner_hwnd, &items) {
        Some(ID_AVAILABLE) => open_or_log("ms-availablenetworks:"),
        Some(ID_SETTINGS) => open_or_log("ms-settings:network"),
        _ => {}
    }
}

fn show_volume_flyout(owner_hwnd: isize) {
    if owner_hwnd == 0 {
        return;
    }
    let (level, muted) = win::sysinfo::volume_state();
    let status = if muted {
        format!("Suara: Bisu ({level}%)")
    } else {
        format!("Suara: {level}%")
    };
    const ID_MIXER: u32 = 1;
    const ID_SOUND_SETTINGS: u32 = 2;
    let items = [
        (0, status.as_str(), false),
        (0, "", false),
        (ID_MIXER, "Mixer volume...", true),
        (ID_SOUND_SETTINGS, "Pengaturan suara", true),
    ];
    match win::shell::show_popup_menu_below(owner_hwnd, &items) {
        Some(ID_MIXER) => open_or_log("sndvol.exe"),
        Some(ID_SOUND_SETTINGS) => open_or_log("ms-settings:sound"),
        _ => {}
    }
}

fn show_notify_flyout(owner_hwnd: isize) {
    if owner_hwnd == 0 {
        return;
    }
    const ID_ACTION_CENTER: u32 = 1;
    const ID_NOTIF_SETTINGS: u32 = 2;
    let items = [
        (ID_ACTION_CENTER, "Buka Pusat Aksi", true),
        (ID_NOTIF_SETTINGS, "Pengaturan notifikasi", true),
    ];
    match win::shell::show_popup_menu_below(owner_hwnd, &items) {
        Some(ID_ACTION_CENTER) => open_or_log("ms-actioncenter:"),
        Some(ID_NOTIF_SETTINGS) => open_or_log("ms-settings:notifications"),
        _ => {}
    }
}

fn show_quick_settings_flyout(owner_hwnd: isize) {
    if owner_hwnd == 0 {
        return;
    }
    const ID_MASHELL: u32 = 1;
    const ID_WINDOWS: u32 = 2;
    const ID_TASKMGR: u32 = 3;
    let items = [
        (ID_MASHELL, "Pengaturan Mashell", true),
        (ID_WINDOWS, "Pengaturan Windows", true),
        (0, "", false),
        (ID_TASKMGR, "Task Manager", true),
    ];
    match win::shell::show_popup_menu_below(owner_hwnd, &items) {
        Some(ID_MASHELL) => settings::show(),
        Some(ID_WINDOWS) => open_or_log("ms-settings:"),
        Some(ID_TASKMGR) => open_or_log("taskmgr.exe"),
        _ => {}
    }
}

fn show_profile_menu(owner_hwnd: isize) {
    if owner_hwnd == 0 {
        return;
    }
    const ID_SETTINGS: u32 = 1;
    const ID_LOCK: u32 = 2;
    const ID_LOGOFF: u32 = 3;
    const ID_SLEEP: u32 = 4;
    const ID_RESTART: u32 = 5;
    const ID_SHUTDOWN: u32 = 6;
    const ID_RELAUNCH: u32 = 7;
    const ID_QUIT: u32 = 8;
    const ID_ABOUT: u32 = 9;

    let about = format!("Tentang Mashell v{}", env!("CARGO_PKG_VERSION"));
    let items = [
        (ID_SETTINGS, "Pengaturan Mashell", true),
        (0, "", false),
        (ID_LOCK, "Kunci", true),
        (ID_LOGOFF, "Keluar akun", true),
        (0, "", false),
        (ID_SLEEP, "Tidur", true),
        (ID_RESTART, "Restart", true),
        (ID_SHUTDOWN, "Matikan", true),
        (0, "", false),
        (ID_RELAUNCH, "Mulai ulang Mashell", true),
        (ID_QUIT, "Keluar Mashell", true),
        (0, "", false),
        (ID_ABOUT, about.as_str(), false),
    ];

    match win::shell::show_popup_menu_below(owner_hwnd, &items) {
        Some(ID_SETTINGS) => settings::show(),
        Some(ID_LOCK) => win::power::lock(),
        Some(ID_LOGOFF) => win::power::log_off(),
        Some(ID_SLEEP) => win::power::sleep(),
        Some(ID_RESTART) => win::power::restart(),
        Some(ID_SHUTDOWN) => win::power::shut_down(),
        Some(ID_RELAUNCH) => {
            if let Ok(exe) = std::env::current_exe() {
                if std::process::Command::new(exe).spawn().is_ok() {
                    quit();
                } else {
                    log::warn("gagal memulai ulang Mashell");
                }
            }
        }
        Some(ID_QUIT) => quit(),
        _ => {}
    }
}
