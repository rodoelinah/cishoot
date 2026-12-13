use std::fs;
use std::path::PathBuf;

use crate::win32::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaveFormat {
    Png,
    Jpeg,
    Bmp,
}

impl SaveFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Bmp => "bmp",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Self::Jpeg,
            "bmp" => Self::Bmp,
            _ => Self::Png,
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Bmp => "bmp",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub hotkey_enabled: bool,
    pub hotkey_mods: u32, // Win32 MOD_* without MOD_NOREPEAT
    pub hotkey_vk: u32,
    pub show_notifications: bool,
    pub keep_selection: bool,
    pub capture_cursor: bool,
    pub last_sel: Option<RECT>,
    pub save_format: SaveFormat,
    pub jpeg_quality: u8, // 1..=100
    pub save_dir: String,
    pub draw_color: u32,
}

pub fn default_save_dir() -> String {
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let p = PathBuf::from(profile).join("Pictures").join("Cishot");
        return p.to_string_lossy().to_string();
    }
    String::new()
}

/// Computes the next sequential screenshot filename in `dir`:
/// `Screenshot.<ext>`, `Screenshot_1.<ext>`, `Screenshot_2.<ext>`, ...
/// If `Screenshot_1131.*` already exists, returns `Screenshot_1132.<ext>`.
pub fn next_screenshot_name(dir: &str, ext: &str) -> String {
    let mut found_base = false;
    let mut max_idx: Option<u64> = None;
    if !dir.is_empty() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
                let stem_lc = stem.to_ascii_lowercase();
                if stem_lc == "screenshot" {
                    found_base = true;
                } else if let Some(rest) = stem_lc.strip_prefix("screenshot_") {
                    if let Ok(n) = rest.parse::<u64>() {
                        max_idx = Some(max_idx.map_or(n, |cur| cur.max(n)));
                    }
                }
            }
        }
    }
    match (found_base, max_idx) {
        (_, Some(n)) => format!("Screenshot_{}.{}", n.saturating_add(1), ext),
        (true, None) => format!("Screenshot_1.{}", ext),
        (false, None) => format!("Screenshot.{}", ext),
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey_enabled: true,
            hotkey_mods: 0,
            hotkey_vk: VK_F1,
            show_notifications: true,
            keep_selection: false,
            capture_cursor: false,
            last_sel: None,
            save_format: SaveFormat::Png,
            jpeg_quality: 100,
            save_dir: default_save_dir(),
            draw_color: 0xFFFF_3B30,
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("cishoot").join("config.ini"))
}

fn parse_bool(s: &str, default: bool) -> bool {
    match s.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => true,
        "0" | "false" | "no" | "off" => false,
        _ => default,
    }
}

fn parse_rect(s: &str) -> Option<RECT> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 4 {
        return None;
    }
    let l = parts[0].trim().parse::<i32>().ok()?;
    let t = parts[1].trim().parse::<i32>().ok()?;
    let r = parts[2].trim().parse::<i32>().ok()?;
    let b = parts[3].trim().parse::<i32>().ok()?;
    if r <= l || b <= t {
        return None;
    }
    Some(RECT::new(l, t, r, b))
}

pub fn load_config() -> Config {
    let mut cfg = Config::default();
    if let Some(p) = config_path() {
        if let Ok(text) = fs::read_to_string(p) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                    continue;
                }
                let Some((k, v)) = line.split_once('=') else { continue };
                let k = k.trim();
                let v = v.trim();
                match k {
                    // Legacy preset key compatibility
                    "hotkey" => match v {
                        "PrintScreen" => {
                            cfg.hotkey_mods = 0;
                            cfg.hotkey_vk = VK_SNAPSHOT;
                        }
                        "Ctrl+Shift+S" => {
                            cfg.hotkey_mods = MOD_CONTROL | MOD_SHIFT;
                            cfg.hotkey_vk = VK_S;
                        }
                        _ => {
                            cfg.hotkey_mods = 0;
                            cfg.hotkey_vk = VK_F1;
                        }
                    },
                    "hotkey_enabled" => cfg.hotkey_enabled = parse_bool(v, true),
                    "hotkey_mods" => {
                        if let Ok(m) = v.parse::<u32>() {
                            cfg.hotkey_mods = m & (MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN);
                        }
                    }
                    "hotkey_vk" => {
                        if let Ok(vk) = v.parse::<u32>() {
                            if vk > 0 && vk < 256 {
                                cfg.hotkey_vk = vk;
                            }
                        }
                    }
                    "show_notifications" => cfg.show_notifications = parse_bool(v, true),
                    "keep_selection" => cfg.keep_selection = parse_bool(v, false),
                    "capture_cursor" => cfg.capture_cursor = parse_bool(v, false),
                    "last_sel" => cfg.last_sel = parse_rect(v),
                    "save_format" => cfg.save_format = SaveFormat::from_str(v),
                    "jpeg_quality" => {
                        if let Ok(q) = v.parse::<u8>() {
                            cfg.jpeg_quality = q.clamp(1, 100);
                        }
                    }
                    "save_dir" => {
                        if !v.is_empty() {
                            cfg.save_dir = v.to_string();
                        }
                    }
                    "draw_color" => {
                        let parsed = if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
                            u32::from_str_radix(hex, 16).ok()
                        } else {
                            v.parse::<u32>().ok()
                        };
                        if let Some(c) = parsed {
                            cfg.draw_color = c | 0xFF00_0000;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    cfg
}

pub fn save_config(cfg: &Config) {
    let Some(p) = config_path() else { return };
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let last_sel_line = match cfg.last_sel {
        Some(r) => format!("last_sel={},{},{},{}\n", r.left, r.top, r.right, r.bottom),
        None => String::new(),
    };
    let body = format!(
        "hotkey_enabled={}\nhotkey_mods={}\nhotkey_vk={}\nshow_notifications={}\nkeep_selection={}\ncapture_cursor={}\n{}save_format={}\njpeg_quality={}\nsave_dir={}\ndraw_color=0x{:08X}\n",
        cfg.hotkey_enabled,
        cfg.hotkey_mods & (MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN),
        cfg.hotkey_vk,
        cfg.show_notifications,
        cfg.keep_selection,
        cfg.capture_cursor,
        last_sel_line,
        cfg.save_format.as_str(),
        cfg.jpeg_quality.clamp(1, 100),
        cfg.save_dir,
        cfg.draw_color,
    );
    let _ = fs::write(p, body);
}

pub fn vk_to_name(vk: u32) -> String {
    match vk {
        VK_SNAPSHOT => return "Prnt Scrn".into(),
        0x70..=0x87 => return format!("F{}", vk - 0x6F), // F1..F24
        0x30..=0x39 => return ((vk as u8) as char).to_string(),
        0x41..=0x5A => return ((vk as u8) as char).to_string(),
        0x20 => return "Space".into(),
        0x09 => return "Tab".into(),
        0x0D => return "Enter".into(),
        0x13 => return "Pause".into(),
        0x2D => return "Insert".into(),
        0x2E => return "Delete".into(),
        0x24 => return "Home".into(),
        0x23 => return "End".into(),
        0x21 => return "PgUp".into(),
        0x22 => return "PgDn".into(),
        _ => {}
    }
    unsafe {
        let scan = MapVirtualKeyW(vk, 0);
        if scan != 0 {
            let mut lp = (scan as i32) << 16;
            if matches!(vk, 0x21..=0x2E | 0x6F) {
                lp |= 1 << 24;
            }
            let mut buf = [0u16; 64];
            let n = GetKeyNameTextW(lp, buf.as_mut_ptr(), buf.len() as i32);
            if n > 0 {
                return String::from_utf16_lossy(&buf[..n as usize]);
            }
        }
    }
    format!("VK_0x{:02X}", vk)
}

pub fn format_hotkey(mods: u32, vk: u32) -> String {
    let mut parts = Vec::new();
    if (mods & MOD_CONTROL) != 0 {
        parts.push("Ctrl".to_string());
    }
    if (mods & MOD_ALT) != 0 {
        parts.push("Alt".to_string());
    }
    if (mods & MOD_SHIFT) != 0 {
        parts.push("Shift".to_string());
    }
    if (mods & MOD_WIN) != 0 {
        parts.push("Win".to_string());
    }
    parts.push(vk_to_name(vk));
    parts.join(" + ")
}
