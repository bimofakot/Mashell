//! Jendela Pengaturan Mashell (D52): dibuat secara lazy lalu disembunyikan saat ditutup.

use std::cell::RefCell;

use slint::ComponentHandle;

use crate::SettingsWindow;
use crate::config::{self, DockMode};
use crate::log;
use crate::win;

thread_local! {
    static SETTINGS: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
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

        win.set_version_text(format!("v{}", env!("CARGO_PKG_VERSION")).into());
        win.set_topbar_hide_fullscreen(config::load_topbar_hide_fullscreen());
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
