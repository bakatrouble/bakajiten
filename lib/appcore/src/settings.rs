//! Persisted appearance settings for the qtbridge frontend.
//!
//! Mirrors `AppSettings` (`frontends/qt/src/core/settings/`): same file
//! (`settings.yaml` in the data dir), same keys, same defaults. The
//! format is a flat `key: value` mapping so both frontends stay
//! interoperable; unknown lines are ignored.

use std::path::PathBuf;

use crate::store::data_dir;

fn memorized_path() -> PathBuf {
    data_dir().join("state.yaml")
}

fn settings_path() -> PathBuf {
    if let Ok(path) = std::env::var("BAKAJITEN_SETTINGS")
        && !path.is_empty()
    {
        return PathBuf::from(path);
    }
    data_dir().join("settings.yaml")
}

/// Write via a temp file + rename so a crash or full disk never
/// leaves a truncated file; failures are logged, not swallowed.
fn write_atomic(path: &std::path::Path, text: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("tmp");
    if let Err(e) = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, path)) {
        eprintln!("cannot save {}: {e}", path.display());
        let _ = std::fs::remove_file(&tmp);
    }
}

/// Icon scheme: `auto` derives from the theme, else forced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Icons {
    #[default]
    Auto,
    Light,
    Dark,
}

impl Icons {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }

    pub fn render(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Reading display script (mirrors `ReadingDisplay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Reading {
    #[default]
    Kana,
    Hepburn,
    Kunrei,
}

impl Reading {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "hepburn" => Self::Hepburn,
            "kunrei" => Self::Kunrei,
            _ => Self::Kana,
        }
    }

    pub fn render(self) -> &'static str {
        match self {
            Self::Kana => "kana",
            Self::Hepburn => "hepburn",
            Self::Kunrei => "kunrei",
        }
    }
}

/// Color theme override (mirrors the requested light/dark/system
/// selector; `System` follows the OS palette like before).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn render(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Plain persisted settings (defaults match the Widgets frontend).
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Interface scale percent, 75–200 in 25% steps.
    pub scale: u32,
    pub style: String,
    pub theme: Theme,
    pub icons: Icons,
    pub reading: Reading,
    pub check_updates: bool,
    /// Selected downloadable font id (empty = system fonts).
    pub font: String,
    /// Primary (Latin) UI font family (empty = built-in default).
    pub latin_font: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scale: 100,
            style: String::new(),
            theme: Theme::System,
            icons: Icons::Auto,
            reading: Reading::Kana,
            check_updates: true,
            font: String::new(),
            latin_font: String::new(),
        }
    }
}

impl Settings {
    /// Snap to the supported 25% steps, clamped to 75–200.
    pub fn snap_scale(raw: u32) -> u32 {
        ((raw as i64 + 12) / 25 * 25).clamp(75, 200) as u32
    }

    pub fn load() -> Self {
        let mut out = Self::default();
        let Ok(text) = std::fs::read_to_string(settings_path()) else {
            return out;
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            match key.trim() {
                "scale" => {
                    if let Ok(v) = value.trim().trim_end_matches('%').parse::<u32>() {
                        out.scale = Self::snap_scale(v);
                    }
                }
                "style" => out.style = value.trim().to_string(),
                "theme" => out.theme = Theme::parse(value),
                "icons" => out.icons = Icons::parse(value),
                "reading" => out.reading = Reading::parse(value),
                "font" => out.font = value.trim().to_string(),
                "latinFont" => out.latin_font = value.trim().to_string(),
                "checkUpdates" => out.check_updates = !matches!(value.trim(), "false" | "0" | "no"),
                _ => {}
            }
        }
        out
    }

    pub fn save(&self) {
        let text = format!(
            "scale: {}\nstyle: {}\ntheme: {}\nicons: {}\nreading: {}\ncheckUpdates: {}\nfont: {}\nlatinFont: {}\n",
            Self::snap_scale(self.scale),
            self.style.trim(),
            self.theme.render(),
            self.icons.render(),
            self.reading.render(),
            if self.check_updates { "true" } else { "false" },
            self.font.trim(),
            self.latin_font.trim(),
        );
        write_atomic(&settings_path(), &text);
    }
}

/// Memorized UI state (separate `state.yaml`, like `MemorizedState`):
/// fixed results-column widths, panel size, skipped update version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memorized {
    pub col0: u32,
    pub col1: u32,
    pub panel_w: u32,
    pub panel_h: u32,
    /// Main window windowed size and maximized flag.
    pub win_w: u32,
    pub win_h: u32,
    pub win_max: bool,
    pub skipped_update_version: String,
}

impl Default for Memorized {
    fn default() -> Self {
        Self {
            col0: 140,
            col1: 140,
            panel_w: 266,
            panel_h: 300,
            win_w: 1100,
            win_h: 750,
            win_max: false,
            skipped_update_version: String::new(),
        }
    }
}

impl Memorized {
    pub fn load() -> Self {
        let mut out = Self::default();
        let Ok(text) = std::fs::read_to_string(memorized_path()) else {
            return out;
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            match key.trim() {
                "skippedUpdateVersion" => {
                    out.skipped_update_version = value.trim().to_string();
                }
                "winMax" => out.win_max = matches!(value.trim(), "true" | "1" | "yes"),
                key => {
                    let parsed = value.trim().parse::<u32>().unwrap_or(0);
                    match key {
                        "col0" => out.col0 = parsed.max(40),
                        "col1" => out.col1 = parsed.max(40),
                        "panelW" => out.panel_w = parsed.clamp(200, 1200),
                        "panelH" => out.panel_h = parsed.clamp(200, 1200),
                        "winW" => out.win_w = parsed.clamp(400, 16000),
                        "winH" => out.win_h = parsed.clamp(300, 16000),
                        _ => {}
                    }
                }
            }
        }
        out
    }

    pub fn save(&self) {
        write_atomic(
            &memorized_path(),
            &format!(
                "col0: {}\ncol1: {}\npanelW: {}\npanelH: {}\nwinW: {}\nwinH: {}\nwinMax: {}\nskippedUpdateVersion: {}\n",
                self.col0,
                self.col1,
                self.panel_w,
                self.panel_h,
                self.win_w,
                self.win_h,
                self.win_max,
                self.skipped_update_version
            ),
        );
    }

    /// Persist the handwriting panel size (resize-grip parity).
    pub fn save_panel_size(width: u32, height: u32) {
        let mut mem = Self::load();
        mem.panel_w = width.clamp(200, 1200);
        mem.panel_h = height.clamp(200, 1200);
        mem.save();
    }

    /// Persist the main window's windowed size and maximized flag.
    pub fn save_window(width: u32, height: u32, maximized: bool) {
        let mut mem = Self::load();
        mem.win_w = width.clamp(400, 16000);
        mem.win_h = height.clamp(300, 16000);
        mem.win_max = maximized;
        mem.save();
    }

    /// Persist the skipped update version ("do not notify").
    pub fn save_skipped_update_version(version: &str) {
        let mut mem = Self::load();
        mem.skipped_update_version = version.to_string();
        mem.save();
    }
}
