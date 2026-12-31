//! Membaca `%APPDATA%\Mashell\config.toml`. Untuk sekarang hanya daftar pin dock.
//!
//! Parser ditulis sendiri untuk subset TOML yang kecil (tabel `[[pin]]` dengan kunci string),
//! supaya tidak menambah dependensi. Kalau format config bertambah rumit, pertimbangkan crate `toml`.
//!
//! Contoh:
//!
//! ```toml
//! [[pin]]
//! name = "File Explorer"
//! target = "explorer.exe"
//!
//! [[pin]]
//! name = "Chrome"
//! target = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"
//! ```

// Dipakai oleh dock pada potongan berikutnya.
#![allow(dead_code)]

use std::path::PathBuf;

/// Satu aplikasi yang di-pin di dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// Nama tampilan (tooltip dan log).
    pub name: String,
    /// Path exe atau perintah yang bisa dibuka ShellExecute (mis. `explorer.exe`).
    pub target: String,
}

/// Pin bawaan bila config tidak ada atau tidak valid. Hanya program bawaan Windows 10.
pub fn default_pins() -> Vec<Pin> {
    vec![
        Pin {
            name: "File Explorer".into(),
            target: "explorer.exe".into(),
        },
        Pin {
            name: "Command Prompt".into(),
            target: "cmd.exe".into(),
        },
    ]
}

pub fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Mashell").join("config.toml"))
}

fn pins_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Mashell").join("pins.toml"))
}

/// Isi berkas terpisah `pins.toml` (D45 / Q17). Daftar dock dan launcher dipisah.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PinsFile {
    /// True bila pengguna pernah mengubah pin dock dari UI (bahkan bila hasilnya kosong).
    pub dock_managed: bool,
    /// True bila pengguna pernah mengubah pin launcher dari UI (bahkan bila hasilnya kosong).
    pub launcher_managed: bool,
    pub dock: Vec<Pin>,
    pub launcher: Vec<Pin>,
}

/// Pin bawaan launcher (D54). Hanya aplikasi umum Windows 10; yang tidak terpasang
/// otomatis disembunyikan saat pencocokan dengan daftar aplikasi / PATH.
pub fn default_launcher_pins() -> Vec<Pin> {
    vec![
        Pin {
            name: "File Explorer".into(),
            target: "explorer.exe".into(),
        },
        Pin {
            name: "Notepad".into(),
            target: "notepad.exe".into(),
        },
        Pin {
            name: "Calculator".into(),
            target: "calc.exe".into(),
        },
        Pin {
            name: "Command Prompt".into(),
            target: "cmd.exe".into(),
        },
        Pin {
            name: "Task Manager".into(),
            target: "taskmgr.exe".into(),
        },
    ]
}

/// Urai teks `pins.toml`.
pub fn parse_pins_file(text: &str) -> (PinsFile, Vec<String>) {
    let mut out = PinsFile::default();
    let mut problems = Vec::new();
    enum Section {
        Top,
        Dock,
        Launcher,
        Other,
    }
    let mut section = Section::Top;
    let mut cur: Option<(Option<String>, Option<String>, usize)> = None;

    fn finish(
        cur: &mut Option<(Option<String>, Option<String>, usize)>,
        target_vec: Option<&mut Vec<Pin>>,
        problems: &mut Vec<String>,
    ) {
        if let Some((name, target, line)) = cur.take() {
            match (name, target) {
                (name, Some(target)) if !target.is_empty() => {
                    if let Some(vec) = target_vec {
                        let name = name
                            .filter(|n| !n.is_empty())
                            .unwrap_or_else(|| target.clone());
                        vec.push(Pin { name, target });
                    }
                }
                _ => problems.push(format!("pin di baris {line} tidak punya `target`")),
            }
        }
    }

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let dest = match section {
                Section::Dock => Some(&mut out.dock),
                Section::Launcher => Some(&mut out.launcher),
                _ => None,
            };
            finish(&mut cur, dest, &mut problems);
            section = match line {
                "[[dock]]" => {
                    out.dock_managed = true;
                    Section::Dock
                }
                "[[launcher]]" => {
                    out.launcher_managed = true;
                    Section::Launcher
                }
                _ => Section::Other,
            };
            if matches!(section, Section::Dock | Section::Launcher) {
                cur = Some((None, None, line_no));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            problems.push(format!("baris {line_no} bukan `kunci = nilai`"));
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if matches!(section, Section::Top) {
            if key == "dock_managed" {
                let v = value.split('#').next().unwrap_or("").trim();
                out.dock_managed = v == "true";
            } else if key == "launcher_managed" {
                let v = value.split('#').next().unwrap_or("").trim();
                out.launcher_managed = v == "true";
            }
            continue;
        }
        let Some(entry) = cur.as_mut() else { continue };
        let Some(s) = parse_string(value) else {
            problems.push(format!("baris {line_no}: nilai `{key}` harus string"));
            continue;
        };
        match key {
            "name" => entry.0 = Some(s),
            "target" => entry.1 = Some(s),
            _ => {}
        }
    }
    let dest = match section {
        Section::Dock => Some(&mut out.dock),
        Section::Launcher => Some(&mut out.launcher),
        _ => None,
    };
    finish(&mut cur, dest, &mut problems);
    (out, problems)
}

fn escape_toml_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Format `PinsFile` ke teks TOML.
pub fn format_pins_file(file: &PinsFile) -> String {
    let mut out = String::from(
        "# Berkas ini dikelola otomatis oleh UI Mashell (Q17 / D45).\n# Sunting pin manual sebaiknya di config.toml bila berkas ini belum ada.\n",
    );
    if file.dock_managed {
        out.push_str("dock_managed = true\n");
    }
    if file.launcher_managed {
        out.push_str("launcher_managed = true\n");
    }
    for p in &file.dock {
        out.push_str("\n[[dock]]\nname = ");
        out.push_str(&escape_toml_string(&p.name));
        out.push_str("\ntarget = ");
        out.push_str(&escape_toml_string(&p.target));
        out.push('\n');
    }
    for p in &file.launcher {
        out.push_str("\n[[launcher]]\nname = ");
        out.push_str(&escape_toml_string(&p.name));
        out.push_str("\ntarget = ");
        out.push_str(&escape_toml_string(&p.target));
        out.push('\n');
    }
    out
}

/// Simpan daftar pin dock ke `%APPDATA%\Mashell\pins.toml` tanpa menyentuh `config.toml`
/// dan tanpa menghapus daftar `[[launcher]]` yang sudah ada.
pub fn save_dock_pins(pins: &[Pin]) -> Result<(), String> {
    let Some(path) = pins_path() else {
        return Err("APPDATA tidak tersedia".into());
    };
    let mut data = std::fs::read_to_string(&path)
        .map(|t| parse_pins_file(&t).0)
        .unwrap_or_default();
    data.dock_managed = true;
    data.dock = pins.to_vec();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
    }
    std::fs::write(&path, format_pins_file(&data))
        .map_err(|e| format!("gagal menulis {}: {e}", path.display()))
}

/// Simpan daftar pin launcher ke `%APPDATA%\Mashell\pins.toml` tanpa menyentuh `config.toml`
/// dan tanpa menghapus daftar `[[dock]]` yang sudah ada.
pub fn save_launcher_pins(pins: &[Pin]) -> Result<(), String> {
    let Some(path) = pins_path() else {
        return Err("APPDATA tidak tersedia".into());
    };
    let mut data = std::fs::read_to_string(&path)
        .map(|t| parse_pins_file(&t).0)
        .unwrap_or_default();
    data.launcher_managed = true;
    data.launcher = pins.to_vec();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("gagal buat folder: {e}"))?;
    }
    std::fs::write(&path, format_pins_file(&data))
        .map_err(|e| format!("gagal menulis {}: {e}", path.display()))
}

/// Baca daftar pin launcher. Memprioritaskan `pins.toml` (jika `launcher_managed = true`, termasuk
/// bila kosong). Bila belum dikelola, jatuh kembali ke `default_launcher_pins()` yang terpasang.
pub fn load_launcher_pins() -> Vec<Pin> {
    if let Some(path) = pins_path()
        && let Ok(text) = std::fs::read_to_string(&path)
    {
        let (pf, problems) = parse_pins_file(&text);
        for p in &problems {
            crate::log::warn(&format!("pins.toml: {p}"));
        }
        if pf.launcher_managed {
            return pf.launcher;
        }
    }
    available_pins(default_launcher_pins(), &crate::dock_model::search_dirs())
}

/// Buang pin bawaan yang programnya tidak ada di PC ini (mis. `notepad.exe` yang sudah dilepas).
/// Hanya untuk bawaan: pin dari config pengguna tetap tampil agar salah ketik terlihat.
fn available_pins(pins: Vec<Pin>, dirs: &[PathBuf]) -> Vec<Pin> {
    pins.into_iter()
        .filter(|p| {
            let found = crate::dock_model::resolve_target(&p.target, dirs).is_some();
            if !found {
                let searched: Vec<_> = dirs.iter().map(|d| d.display().to_string()).collect();
                crate::log::info(&format!(
                    "pin bawaan disembunyikan: {} ({} tidak ada di: {})",
                    p.name,
                    p.target,
                    searched.join("; ")
                ));
            }
            found
        })
        .collect()
}

fn installed_default_pins() -> Vec<Pin> {
    available_pins(default_pins(), &crate::dock_model::search_dirs())
}

/// Baca daftar pin dock. Memprioritaskan `pins.toml` (jika `dock_managed = true`, termasuk bila
/// kosong). Bila tidak ada, jatuh kembali ke `config.toml`, lalu ke pin bawaan.
pub fn load_pins() -> Vec<Pin> {
    if let Some(path) = pins_path()
        && let Ok(text) = std::fs::read_to_string(&path)
    {
        let (pf, problems) = parse_pins_file(&text);
        for p in &problems {
            crate::log::warn(&format!("pins.toml: {p}"));
        }
        if pf.dock_managed {
            return pf.dock;
        }
    }
    let Some(path) = config_path() else {
        return installed_default_pins();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return installed_default_pins();
    };
    let (pins, problems) = parse_pins(&text);
    for p in &problems {
        crate::log::warn(&format!("config.toml: {p}"));
    }
    if pins.is_empty() {
        installed_default_pins()
    } else {
        pins
    }
}

/// Mode visibilitas dock (D47 / Q19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockMode {
    /// Selalu tampil di bawah layar.
    Always,
    /// Smart auto-hide (intellihide): sembunyi bila ada jendela menutupi dock atau layar penuh.
    #[default]
    Intellihide,
    /// Selalu sembunyi, muncul saat kursor diarahkan ke tepi bawah layar.
    AutoHide,
}

/// Baca `dock_mode` dari bagian atas `config.toml`. Bawaan: `intellihide` (D47).
pub fn load_dock_mode() -> DockMode {
    let Some(path) = config_path() else {
        return DockMode::default();
    };
    std::fs::read_to_string(path)
        .map(|t| parse_dock_mode(&t))
        .unwrap_or_default()
}

pub fn parse_dock_mode(text: &str) -> DockMode {
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            break;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "dock_mode" {
            let v = value
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_ascii_lowercase();
            return match v.as_str() {
                "always" => DockMode::Always,
                "auto_hide" | "autohide" | "auto-hide" => DockMode::AutoHide,
                "intellihide" | "smart" => DockMode::Intellihide,
                _ => DockMode::default(),
            };
        }
    }
    DockMode::default()
}

/// Apakah topbar otomatis sembunyi saat aplikasi layar penuh aktif (D47 / Q19). Bawaan: `true`.
pub fn load_topbar_hide_fullscreen() -> bool {
    let Some(path) = config_path() else {
        return true;
    };
    std::fs::read_to_string(path)
        .map(|t| parse_topbar_hide_fullscreen(&t))
        .unwrap_or(true)
}

pub fn parse_topbar_hide_fullscreen(text: &str) -> bool {
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            break;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "topbar_hide_fullscreen" {
            let v = value.split('#').next().unwrap_or("").trim();
            return v != "false";
        }
    }
    true
}

/// Ubah atau sisipkan satu kunci tingkat atas (sebelum tabel `[...]` pertama) di teks TOML
/// tanpa merusak komentar maupun isi tabel di bawahnya.
pub fn upsert_top_level_key(text: &str, key: &str, value_toml: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(ToString::to_string).collect();
    let new_line = format!("{key} = {value_toml}");
    let mut insert_at = lines.len();

    for (i, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.starts_with('[') {
            insert_at = i;
            break;
        }
        if let Some((k, _)) = trimmed.split_once('=') {
            if k.trim() == key {
                lines[i] = new_line;
                let mut out = lines.join("\n");
                out.push('\n');
                return out;
            }
        }
    }

    lines.insert(insert_at, new_line);
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn write_top_level_key(key: &str, value_toml: &str) -> Result<(), String> {
    let path = config_path().ok_or_else(|| "folder konfigurasi tidak ditemukan".to_string())?;
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let updated = upsert_top_level_key(&existing, key, value_toml);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&path, updated).map_err(|e| format!("gagal menulis config.toml: {e}"))
}

pub fn save_dock_mode(mode: DockMode) -> Result<(), String> {
    let value = match mode {
        DockMode::Always => "\"always\"",
        DockMode::Intellihide => "\"intellihide\"",
        DockMode::AutoHide => "\"auto_hide\"",
    };
    write_top_level_key("dock_mode", value)
}

pub fn save_topbar_hide_fullscreen(hide: bool) -> Result<(), String> {
    write_top_level_key(
        "topbar_hide_fullscreen",
        if hide { "true" } else { "false" },
    )
}

pub fn save_check_updates(enabled: bool) -> Result<(), String> {
    write_top_level_key("check_updates", if enabled { "true" } else { "false" })
}

pub fn save_resilience(enabled: bool) -> Result<(), String> {
    write_top_level_key("resilience", if enabled { "true" } else { "false" })
}

pub fn save_hide_taskbar(enabled: bool) -> Result<(), String> {
    write_top_level_key("hide_taskbar", if enabled { "true" } else { "false" })
}

pub fn save_autostart(enabled: bool) -> Result<(), String> {
    write_top_level_key("autostart", if enabled { "true" } else { "false" })
}

pub fn save_theme(theme: &str) -> Result<(), String> {
    let val = format!("\"{}\"", theme.trim());
    write_top_level_key("theme", &val)
}

fn load_top_level_str(key_name: &str) -> Option<String> {
    let path = config_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    parse_top_level_str(&text, key_name)
}

pub fn parse_top_level_str(text: &str, key_name: &str) -> Option<String> {
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            break;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == key_name {
            let value = value.split('#').next().unwrap_or("").trim();
            return Some(value.trim_matches('"').to_owned());
        }
    }
    None
}

fn load_top_level_bool(key_name: &str, default: bool) -> bool {
    let Some(path) = config_path() else {
        return default;
    };
    std::fs::read_to_string(path)
        .map(|t| parse_top_level_bool(&t, key_name, default))
        .unwrap_or(default)
}

pub fn parse_top_level_bool(text: &str, key_name: &str, default: bool) -> bool {
    match parse_top_level_str(text, key_name).as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

/// Apakah cek pembaruan aktif (D35). Bawaan aktif; matikan dengan `check_updates = false` di bagian
/// paling atas `config.toml` (sebelum tabel `[[pin]]` pertama).
pub fn load_check_updates() -> bool {
    load_top_level_bool("check_updates", true)
}

pub fn parse_check_updates(text: &str) -> bool {
    parse_top_level_bool(text, "check_updates", true)
}

/// Ketahanan appbar & DPI (D37). Bawaan nonaktif hingga dinyalakan di Pengaturan/`config.toml`.
pub fn load_resilience() -> bool {
    load_top_level_bool("resilience", false)
}

/// Sembunyikan taskbar Windows penuh (D26).
pub fn load_hide_taskbar() -> bool {
    load_top_level_bool("hide_taskbar", false)
}

/// Autostart opt-in (D27). Wajib mati secara bawaan.
pub fn load_autostart() -> bool {
    load_top_level_bool("autostart", false)
}

/// Tema warna UI (`dark`, `light`, `midnight`, `ocean`). Bawaan `dark`.
pub fn load_theme() -> String {
    match load_top_level_str("theme").as_deref() {
        Some("light") => "light".into(),
        Some("midnight") => "midnight".into(),
        Some("ocean") => "ocean".into(),
        _ => "dark".into(),
    }
}

/// Urai teks config. Mengembalikan pin yang valid dan daftar masalah (satu string per masalah).
pub fn parse_pins(text: &str) -> (Vec<Pin>, Vec<String>) {
    let mut pins = Vec::new();
    let mut problems = Vec::new();
    // Pin yang sedang dibaca: (nama, target, nomor baris awal).
    let mut cur: Option<(Option<String>, Option<String>, usize)> = None;

    fn finish(
        cur: &mut Option<(Option<String>, Option<String>, usize)>,
        pins: &mut Vec<Pin>,
        problems: &mut Vec<String>,
    ) {
        if let Some((name, target, line)) = cur.take() {
            match (name, target) {
                (name, Some(target)) if !target.is_empty() => {
                    // Pin tanpa nama memakai target sebagai nama.
                    let name = name
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| target.clone());
                    pins.push(Pin { name, target });
                }
                _ => problems.push(format!("pin di baris {line} tidak punya `target`")),
            }
        }
    }

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[pin]]" {
            finish(&mut cur, &mut pins, &mut problems);
            cur = Some((None, None, line_no));
            continue;
        }
        if line.starts_with('[') {
            // Tabel lain: belum dikenal, abaikan isinya sampai tabel pin berikutnya.
            finish(&mut cur, &mut pins, &mut problems);
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            problems.push(format!("baris {line_no} bukan `kunci = nilai`"));
            continue;
        };
        let Some(entry) = cur.as_mut() else { continue };
        let key = key.trim();
        let Some(value) = parse_string(value.trim()) else {
            problems.push(format!("baris {line_no}: nilai `{key}` harus string"));
            continue;
        };
        match key {
            "name" => entry.0 = Some(value),
            "target" => entry.1 = Some(value),
            _ => {} // kunci lain diabaikan agar config baru tetap terbaca versi lama
        }
    }
    finish(&mut cur, &mut pins, &mut problems);

    (pins, problems)
}

/// String TOML dasar `"..."` (escape `\\`, `\"`, `\n`, `\t`) atau literal `'...'`.
/// Komentar setelah nilai (`# ...`) diabaikan.
fn parse_string(v: &str) -> Option<String> {
    let mut chars = v.chars();
    match chars.next()? {
        '\'' => {
            let rest = &v[1..];
            let end = rest.find('\'')?;
            Some(rest[..end].to_string())
        }
        '"' => {
            let mut out = String::new();
            let mut escaped = false;
            for c in chars {
                if escaped {
                    out.push(match c {
                        'n' => '\n',
                        't' => '\t',
                        other => other, // termasuk `\\` dan `\"`
                    });
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    return Some(out);
                } else {
                    out.push(c);
                }
            }
            None // tanda kutip penutup tidak ada
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dock_mode_dan_topbar_fullscreen_default_dan_parse() {
        assert_eq!(parse_dock_mode(""), DockMode::Intellihide);
        assert_eq!(parse_dock_mode("dock_mode = \"always\""), DockMode::Always);
        assert_eq!(
            parse_dock_mode("dock_mode = \"auto_hide\" # sembunyi"),
            DockMode::AutoHide
        );
        assert_eq!(
            parse_dock_mode("dock_mode = 'intellihide'"),
            DockMode::Intellihide
        );
        assert_eq!(
            parse_dock_mode("[[pin]]\ndock_mode = \"always\""),
            DockMode::Intellihide
        );
        assert!(parse_topbar_hide_fullscreen(""));
        assert!(!parse_topbar_hide_fullscreen(
            "topbar_hide_fullscreen = false"
        ));
        assert!(parse_topbar_hide_fullscreen(
            "[[pin]]\ntopbar_hide_fullscreen = false"
        ));
    }

    #[test]
    fn check_updates_bawaan_aktif_dan_bisa_dimatikan() {
        use super::parse_check_updates as p;
        assert!(p(""));
        assert!(p("check_updates = true"));
        assert!(!p(
            "# komentar\ncheck_updates = false # matikan\n[[pin]]\ntarget = \"a\""
        ));
        // Di bawah tabel tidak dihitung.
        assert!(p("[[pin]]\ncheck_updates = false"));
    }

    use super::*;

    #[test]
    fn membaca_dua_pin() {
        let t = r#"
# komentar
[[pin]]
name = "File Explorer"
target = "explorer.exe"

[[pin]]
name = 'Chrome'
target = "C:\\Program Files\\Google\\chrome.exe"  # path
"#;
        let (pins, problems) = parse_pins(t);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(pins.len(), 2);
        assert_eq!(pins[0].target, "explorer.exe");
        assert_eq!(pins[1].name, "Chrome");
        assert_eq!(pins[1].target, r"C:\Program Files\Google\chrome.exe");
    }

    #[test]
    fn pin_tanpa_target_dilewati_dan_dilaporkan() {
        let (pins, problems) = parse_pins("[[pin]]\nname = \"X\"\n");
        assert!(pins.is_empty());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn nama_kosong_memakai_target() {
        let (pins, problems) = parse_pins("[[pin]]\ntarget = \"a.exe\"\n");
        assert!(problems.is_empty());
        assert_eq!(pins[0].name, "a.exe");
    }

    #[test]
    fn nilai_bukan_string_dilaporkan() {
        let (pins, problems) = parse_pins("[[pin]]\nname = 5\ntarget = \"a.exe\"\n");
        assert_eq!(pins.len(), 1);
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn kunci_tak_dikenal_dan_tabel_lain_diabaikan() {
        let t = "[tema]\nwarna = \"x\"\n[[pin]]\nname = \"A\"\ntarget = \"a.exe\"\nikon = \"z\"\n";
        let (pins, problems) = parse_pins(t);
        assert!(problems.is_empty());
        assert_eq!(pins.len(), 1);
    }

    #[test]
    fn kutip_tak_tertutup_ditolak() {
        assert_eq!(parse_string("\"abc"), None);
    }

    #[test]
    fn pin_bawaan_yang_tidak_ada_disembunyikan() {
        let dir = std::env::temp_dir().join(format!("mashell-pin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cmd.exe"), b"x").unwrap();
        let left = available_pins(default_pins(), std::slice::from_ref(&dir));
        let names: Vec<_> = left.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Command Prompt"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn pins_file_roundtrip_dock_dan_launcher_terpisah() {
        let original = PinsFile {
            dock_managed: true,
            launcher_managed: true,
            dock: vec![Pin {
                name: "File Explorer".into(),
                target: r"C:\Windows\explorer.exe".into(),
            }],
            launcher: vec![Pin {
                name: "Notepad".into(),
                target: "notepad.exe".into(),
            }],
        };
        let text = format_pins_file(&original);
        let (parsed, problems) = parse_pins_file(&text);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(parsed, original);
    }

    #[test]
    fn pins_file_dock_managed_bisa_kosong() {
        let original = PinsFile {
            dock_managed: true,
            launcher_managed: false,
            dock: Vec::new(),
            launcher: Vec::new(),
        };
        let text = format_pins_file(&original);
        let (parsed, problems) = parse_pins_file(&text);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(parsed.dock_managed);
        assert!(parsed.dock.is_empty());
    }

    #[test]
    fn upsert_top_level_key_tidak_merusak_tabel() {
        let initial = "# komentar\ncheck_updates = true\n\n[[pin]]\nname = \"App\"\n";
        let updated = upsert_top_level_key(initial, "check_updates", "false");
        assert!(updated.contains("check_updates = false"));
        assert!(updated.contains("[[pin]]\nname = \"App\""));

        let inserted = upsert_top_level_key(&updated, "dock_mode", "\"auto_hide\"");
        assert!(inserted.contains("dock_mode = \"auto_hide\""));
        assert!(inserted.find("dock_mode").unwrap() < inserted.find("[[pin]]").unwrap());
    }

    #[test]
    fn pin_bawaan_launcher_yang_tidak_ada_disembunyikan() {
        let dir = std::env::temp_dir().join(format!("mashell-lpin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notepad.exe"), b"x").unwrap();
        std::fs::write(dir.join("calc.exe"), b"x").unwrap();
        let left = available_pins(default_launcher_pins(), std::slice::from_ref(&dir));
        let names: Vec<_> = left.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Notepad", "Calculator"]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
