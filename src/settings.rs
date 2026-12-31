//! Jendela Pengaturan Mashell (D52): dibuat secara lazy lalu disembunyikan saat ditutup.

use std::cell::RefCell;
use std::sync::{Mutex, OnceLock};

use slint::ComponentHandle;

use crate::config::{self, DockMode};
use crate::log;
use crate::update;
use crate::win;
use crate::{SettingsWindow, Theme};

thread_local! {
    static SETTINGS: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
}

type UpdateLabelCb = Box<dyn Fn(String) + Send + Sync + 'static>;
static UPDATE_LABEL_CB: OnceLock<Mutex<Option<UpdateLabelCb>>> = OnceLock::new();

pub fn set_update_label_handler(cb: impl Fn(String) + Send + Sync + 'static) {
    let lock = UPDATE_LABEL_CB.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(Box::new(cb));
    }
}

fn forward_update_label(text: String) {
    if let Some(lock) = UPDATE_LABEL_CB.get()
        && let Ok(guard) = lock.lock()
        && let Some(cb) = guard.as_ref()
    {
        cb(text);
    }
}

fn set_status(msg: &str) {
    SETTINGS.with(|cell| {
        if let Some(w) = cell.borrow().as_ref() {
            w.set_status_text(msg.into());
        }
    });
}

pub fn show() {
    SETTINGS.with(|cell| {
        let mut slot = cell.borrow_mut();
        let win = match slot.as_ref() {
            Some(w) => w,
            None => {
                let Ok(w) = SettingsWindow::new() else {
                    log::warn("gagal membuat jendela pengaturan");
                    return;
                };
                w.on_select_theme(|mode| {
                    if let Err(e) = config::save_theme(mode.as_str()) {
                        log::warn(&e);
                        set_status("Gagal menyimpan config.toml");
                        return;
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.global::<Theme>().set_mode(mode.clone());
                            s.set_theme_mode(mode);
                            s.set_status_text("Tema diterapkan dan disimpan.".into());
                        }
                    });
                });
                w.on_toggle_topbar_fullscreen(|val| {
                    if let Err(e) = config::save_topbar_hide_fullscreen(val) {
                        log::warn(&e);
                        set_status("Gagal menyimpan config.toml");
                        return;
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.set_topbar_hide_fullscreen(val);
                            s.set_status_text(
                                "Tersimpan. Berlaku setelah mulai ulang Mashell.".into(),
                            );
                        }
                    });
                });
                w.on_toggle_hide_taskbar(|val| {
                    if let Err(e) = config::save_hide_taskbar(val) {
                        log::warn(&e);
                        set_status("Gagal menyimpan config.toml");
                        return;
                    }
                    if val {
                        win::taskbar::hide();
                    } else {
                        win::taskbar::restore();
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.set_hide_taskbar(val);
                            s.set_status_text(if val {
                                "Taskbar Windows disembunyikan.".into()
                            } else {
                                "Taskbar Windows dipulihkan.".into()
                            });
                        }
                    });
                });
                w.on_toggle_autostart(|val| {
                    if let Err(e) = win::autostart::set_enabled(val) {
                        log::warn(&e);
                        set_status(&format!("Gagal mengatur autostart: {e}"));
                        return;
                    }
                    if let Err(e) = config::save_autostart(val) {
                        log::warn(&e);
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.set_autostart(val);
                            s.set_status_text(if val {
                                "Autostart diaktifkan.".into()
                            } else {
                                "Autostart dimatikan.".into()
                            });
                        }
                    });
                });
                w.on_toggle_resilience(|val| {
                    if let Err(e) = config::save_resilience(val) {
                        log::warn(&e);
                        set_status("Gagal menyimpan config.toml");
                        return;
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.set_resilience(val);
                            s.set_status_text(
                                "Tersimpan. Berlaku setelah mulai ulang Mashell.".into(),
                            );
                        }
                    });
                });
                w.on_toggle_check_updates(|val| {
                    if let Err(e) = config::save_check_updates(val) {
                        log::warn(&e);
                        set_status("Gagal menyimpan config.toml");
                        return;
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.set_check_updates(val);
                            s.set_status_text(
                                "Tersimpan. Berlaku setelah mulai ulang Mashell.".into(),
                            );
                        }
                    });
                });
                w.on_select_dock_mode(|mode_str| {
                    let mode = match mode_str.as_str() {
                        "always" => DockMode::Always,
                        "auto" => DockMode::AutoHide,
                        _ => DockMode::Intellihide,
                    };
                    if let Err(e) = config::save_dock_mode(mode) {
                        log::warn(&e);
                        set_status("Gagal menyimpan config.toml");
                        return;
                    }
                    SETTINGS.with(|c| {
                        if let Some(s) = c.borrow().as_ref() {
                            s.set_dock_mode(mode_str);
                            s.set_status_text(
                                "Tersimpan. Berlaku setelah mulai ulang Mashell.".into(),
                            );
                        }
                    });
                });
                w.on_check_updates_now(|| {
                    set_status("Memeriksa pembaruan di GitHub...");
                    update::check_now(forward_update_label, |res| {
                        let msg = match res {
                            Ok(Some(v)) => {
                                format!("Tersedia versi baru v{v} (lihat pil di bar atas).")
                            }
                            Ok(None) => {
                                format!("Sudah versi terbaru (v{}).", env!("CARGO_PKG_VERSION"))
                            }
                            Err(e) => format!("Gagal memeriksa pembaruan: {e}"),
                        };
                        let _ = slint::invoke_from_event_loop(move || set_status(&msg));
                    });
                });
                w.on_open_config(|| {
                    if let Some(p) = config::config_path() {
                        let _ = win::shell::open(&p.to_string_lossy());
                    }
                });
                w.on_close_requested(|| {
                    hide();
                });
                w.window().on_close_requested(|| {
                    hide();
                    slint::CloseRequestResponse::HideWindow
                });
                slot.insert(w)
            }
        };

        let theme = config::load_theme();
        win.global::<Theme>().set_mode(theme.clone().into());
        win.set_theme_mode(theme.into());
        win.set_version_text(format!("v{}", env!("CARGO_PKG_VERSION")).into());
        win.set_topbar_hide_fullscreen(config::load_topbar_hide_fullscreen());
        win.set_hide_taskbar(config::load_hide_taskbar());
        win.set_autostart(win::autostart::is_enabled() || config::load_autostart());
        win.set_resilience(config::load_resilience());
        win.set_check_updates(config::load_check_updates());
        let mode = match config::load_dock_mode() {
            DockMode::Always => "always",
            DockMode::Intellihide => "smart",
            DockMode::AutoHide => "auto",
        };
        win.set_dock_mode(mode.into());
        win.set_status_text("".into());
        let _ = win.show();
    });
}

pub fn hide() {
    SETTINGS.with(|cell| {
        if let Some(w) = cell.borrow().as_ref() {
            let _ = w.hide();
        }
    });
}
