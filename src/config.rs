use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub scan_up: u32,
    pub scan_down: u32,
    pub scan_left: u32,
    pub scan_right: u32,
    pub hotkey_vk: u32,
    pub lock_other_numpad: bool,
    pub auto_numlock_off: bool,
    pub auto_check_update: bool,
    pub show_panel_on_start: bool,
    pub language: String,
    pub github_repo: String,
    pub report_webhook: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            scan_up: 0x48,    // Numpad 8
            scan_down: 0x4C,  // Numpad 5
            scan_left: 0x4B,  // Numpad 4
            scan_right: 0x4D, // Numpad 6
            hotkey_vk: 0x78,  // F9
            lock_other_numpad: true,
            auto_numlock_off: true,
            auto_check_update: true,
            show_panel_on_start: false,
            language: String::from("auto"),
            github_repo: String::from("huyvu2512/numpad2arrow"),
            report_webhook: String::from("https://numpad.huyvu2512.io.vn/api/report"),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("numpad2arrow").join("config.ini")
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let path = Self::config_path();
        let Ok(content) = fs::read_to_string(path) else {
            return cfg;
        };

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "scan_up" => {
                        if let Ok(n) = parse_u32(v) {
                            cfg.scan_up = n;
                        }
                    }
                    "scan_down" => {
                        if let Ok(n) = parse_u32(v) {
                            cfg.scan_down = n;
                        }
                    }
                    "scan_left" => {
                        if let Ok(n) = parse_u32(v) {
                            cfg.scan_left = n;
                        }
                    }
                    "scan_right" => {
                        if let Ok(n) = parse_u32(v) {
                            cfg.scan_right = n;
                        }
                    }
                    "hotkey_vk" => {
                        if let Ok(n) = parse_u32(v) {
                            cfg.hotkey_vk = n;
                        }
                    }
                    "lock_other_numpad" => cfg.lock_other_numpad = v == "1" || v == "true",
                    "auto_numlock_off" => cfg.auto_numlock_off = v == "1" || v == "true",
                    "auto_check_update" => cfg.auto_check_update = v == "1" || v == "true",
                    "show_panel_on_start" => cfg.show_panel_on_start = v == "1" || v == "true",
                    "language" => {
                        if !v.is_empty() {
                            cfg.language = v.to_string();
                        }
                    }
                    "github_repo" => {
                        if !v.is_empty() {
                            cfg.github_repo = v.to_string();
                        }
                    }
                    "report_webhook" => {
                        if !v.is_empty() {
                            cfg.report_webhook = v.to_string();
                        }
                    }
                    _ => {}
                }
            }
        }
        cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let data = format!(
            "scan_up=0x{:02X}\nscan_down=0x{:02X}\nscan_left=0x{:02X}\nscan_right=0x{:02X}\nhotkey_vk=0x{:02X}\nlock_other_numpad={}\nauto_numlock_off={}\nauto_check_update={}\nshow_panel_on_start={}\nlanguage={}\ngithub_repo={}\nreport_webhook={}\n",
            self.scan_up,
            self.scan_down,
            self.scan_left,
            self.scan_right,
            self.hotkey_vk,
            if self.lock_other_numpad { 1 } else { 0 },
            if self.auto_numlock_off { 1 } else { 0 },
            if self.auto_check_update { 1 } else { 0 },
            if self.show_panel_on_start { 1 } else { 0 },
            self.language,
            self.github_repo,
            self.report_webhook
        );
        let _ = fs::write(path, data);
    }
}

fn parse_u32(s: &str) -> Result<u32, std::num::ParseIntError> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16)
    } else {
        s.parse::<u32>()
    }
}

pub fn numpad_scan_name(scan: u32) -> &'static str {
    match scan {
        0x47 => "Numpad 7",
        0x48 => "Numpad 8",
        0x49 => "Numpad 9",
        0x4A => "Numpad -",
        0x4B => "Numpad 4",
        0x4C => "Numpad 5",
        0x4D => "Numpad 6",
        0x4E => "Numpad +",
        0x4F => "Numpad 1",
        0x50 => "Numpad 2",
        0x51 => "Numpad 3",
        0x52 => "Numpad 0",
        0x53 => "Numpad .",
        0x37 => "Numpad *",
        _ => "Numpad ?",
    }
}

pub fn is_valid_numpad_non_extended(scan: u32) -> bool {
    matches!(
        scan,
        0x37 | 0x47 | 0x48 | 0x49 | 0x4A | 0x4B | 0x4C | 0x4D | 0x4E | 0x4F | 0x50 | 0x51 | 0x52
            | 0x53
    )
}

pub fn vk_name(vk: u32) -> String {
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x09 => "Tab".to_string(),
        0x13 => "Pause".to_string(),
        0x14 => "CapsLock".to_string(),
        0x20 => "Space".to_string(),
        0x21 => "PageUp".to_string(),
        0x22 => "PageDown".to_string(),
        0x23 => "End".to_string(),
        0x24 => "Home".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x91 => "ScrollLock".to_string(),
        0xC0 => "~".to_string(),
        _ => format!("Key 0x{:02X}", vk),
    }
}
