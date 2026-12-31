//! Stub non-Windows: hanya untuk `cargo check` di Linux. Tidak melakukan apa-apa.

pub mod appbar {
    #[derive(Debug, Clone, Copy)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }
    pub fn register_top(_hwnd: isize, _height: i32) -> Option<Rect> {
        None
    }
    pub fn reposition_top(_hwnd: isize, _height: i32) {}
    pub fn reregister_top(_hwnd: isize, _height: i32) -> Option<Rect> {
        None
    }
    pub fn unregister() {}
}

pub mod resilience {
    #[allow(dead_code)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ShellEvent {
        TaskbarCreated,
        DisplayChanged,
        Resume,
    }
    pub fn start(_on_event: impl Fn(ShellEvent) + Send + 'static) {}
    pub fn stop() {}
}

pub mod autostart {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set_enabled(_enable: bool) -> Result<(), String> {
        Ok(())
    }
}

pub mod taskbar {
    pub fn hide() {}
    pub fn restore() {}
    pub fn force_restore() {}
}

pub mod tray {
    #[allow(dead_code)]
    #[derive(Debug, Clone)]
    pub struct TrayIconItem {
        pub label: String,
        pub owner_hwnd: isize,
        pub callback_msg: u32,
        pub icon_id: u32,
    }
    pub fn list_icons() -> Vec<TrayIconItem> {
        Vec::new()
    }
    pub fn activate(_item: &TrayIconItem, _right_click: bool) {}
}

pub mod media {
    #[allow(dead_code)]
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct MediaState {
        pub active: bool,
        pub playing: bool,
        pub title: String,
        pub artist: String,
    }
    pub fn start(_on_change: impl Fn(MediaState) + Send + 'static) {}
    pub fn stop() {}
    pub fn play_pause() {}
    pub fn next() {}
    pub fn previous() {}
}

pub mod window {
    pub fn set_tool_window(_hwnd: isize, _no_activate: bool) {}
    pub fn screen_size() -> (i32, i32) {
        (1920, 1080)
    }
    pub fn is_foreground(_hwnd: isize) -> bool {
        false
    }
    pub fn bring_to_front(_hwnd: isize) {}
    pub fn cursor_pos() -> Option<(i32, i32)> {
        None
    }
    pub fn window_rect(_hwnd: isize) -> Option<(i32, i32, i32, i32)> {
        None
    }
    pub fn set_visible(_hwnd: isize, _visible: bool) {}
    pub fn is_desktop_or_shell(_hwnd: isize) -> bool {
        false
    }
}

pub mod instance {
    pub fn listen(_on_quit: impl FnOnce() + Send + 'static) {}
    pub fn request_quit(_timeout: std::time::Duration) -> bool {
        true
    }
}

pub mod hotkey {
    #[allow(dead_code)]
    #[derive(Debug, Clone, Copy)]
    pub enum Action {
        Quit,
        ToggleLauncher,
    }
    pub fn spawn(_on_action: impl Fn(Action) + Send + 'static) {}
}

pub mod shell {
    pub fn open(_target: &str) -> Result<(), isize> {
        Err(0)
    }
    pub fn recycle_bin_items() -> Option<u64> {
        None
    }
    pub fn empty_recycle_bin(_owner_hwnd: isize) {}
    pub fn start_recycle_bin_watch(_on_change: impl Fn() + Send + 'static) -> bool {
        false
    }
    pub fn stop_recycle_bin_watch() {}
    pub fn spawn_self_hidden(_arg: &str) -> Option<std::process::Child> {
        None
    }
    pub fn run_hidden(_program: &str, _args: &[&str]) -> Option<(bool, String)> {
        None
    }
    pub fn show_popup_menu(_owner_hwnd: isize, _items: &[(u32, &str, bool)]) -> Option<u32> {
        None
    }
}

pub mod power {
    pub fn lock() {}
    pub fn log_off() {}
    pub fn sleep() {}
    pub fn restart() {}
    pub fn shut_down() {}
}

pub mod shortcuts {
    pub fn scan_apps() -> Vec<crate::appcache::AppRaw> {
        Vec::new()
    }
    pub fn pin_icons(_pins: &[crate::config::Pin]) -> Vec<crate::appcache::AppRaw> {
        Vec::new()
    }
}

pub mod sysinfo {
    pub struct CpuSampler;
    impl CpuSampler {
        pub fn new() -> Self {
            CpuSampler
        }
        pub fn sample(&mut self) -> Option<f32> {
            None
        }
    }
    pub fn ram_gb() -> Option<(f64, f64)> {
        None
    }
    pub fn local_clock() -> Clock {
        Clock::default()
    }
    pub fn user_name() -> String {
        String::new()
    }
    pub fn user_avatar_path() -> Option<std::path::PathBuf> {
        None
    }
    pub fn wifi_signal_bars() -> i32 {
        3
    }
    pub fn volume_state() -> (i32, bool) {
        (100, false)
    }
    #[derive(Default, Clone, Copy)]
    pub struct Clock {
        pub day_of_week: u16,
        pub day: u16,
        pub month: u16,
        pub hour: u16,
        pub minute: u16,
    }
}

#[allow(dead_code)]
pub mod windows_watch {
    #[derive(Debug, Clone)]
    pub struct AppWindow {
        pub hwnd: isize,
        pub title: String,
        pub exe: String,
        pub aumid: String,
    }
    pub fn list_windows() -> Vec<AppWindow> {
        Vec::new()
    }
    pub fn foreground() -> isize {
        0
    }
    pub fn activate(_hwnd: isize) {}
    pub fn minimize(_hwnd: isize) {}
    pub fn close_window(_hwnd: isize) {}
    pub fn start(_on_event: impl Fn() + 'static) -> usize {
        0
    }
    pub fn stop() {}
    pub fn run_diagnostic(_seconds: u64) {}
}
