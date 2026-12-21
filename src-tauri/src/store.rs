//! Everything Vela remembers, kept as small JSON files in one folder.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// The first-run guide has been completed.
    pub ready: bool,
    /// "auto", "en" or "it".
    pub lang: String,
    pub theme: String,
    pub layout: String,
    pub text: f32,
    /// "full", "soft" or "off".
    pub motion: String,
    pub sound: bool,
    /// "auto", "vela", "wood", "glass", "deep" and the others of the list.
    pub sound_pack: String,
    pub rumble: bool,
    /// How strong, from 0 to 1.
    pub rumble_level: f32,
    /// "auto", "xbox", "playstation" or "nintendo".
    pub glyphs: String,
    pub disabled_sources: Vec<String>,
    pub online_art: bool,
    pub open_at_login: bool,
    pub open_on_pad: bool,
    pub hide_on_pad_off: bool,
    /// Apps shown on Home, by id.
    pub pinned_apps: Vec<String>,
    /// "Controller as a mouse" choice for each app, by game id or program name.
    pub pad_mouse: HashMap<String, bool>,
}

impl Settings {
    /// Themes that no longer exist become the closest one that does.
    pub fn renewed(mut self) -> Self {
        self.theme = match self.theme.as_str() {
            "bonaccia" | "carta" | "carbone" | "radar" | "salotto" | "arcade" | "bosco" => "maestrale".into(),
            "grafite" => "nero".into(),
            _ => self.theme,
        };
        // Before there were levels, vibration was only on or off.
        if !self.rumble {
            self.rumble_level = 0.0;
        }
        // Two sound styles nobody missed.
        if matches!(self.sound_pack.as_str(), "retro" | "air") {
            self.sound_pack = "auto".into();
        }
        if self.layout == "focus" {
            self.layout = "carousel".into();
        }
        self
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ready: false,
            lang: "auto".into(),
            theme: "maestrale".into(),
            layout: "carousel".into(),
            text: 1.0,
            motion: "full".into(),
            sound: true,
            sound_pack: "auto".into(),
            rumble: true,
            rumble_level: 0.5,
            glyphs: "auto".into(),
            disabled_sources: vec![],
            online_art: true,
            open_at_login: false,
            open_on_pad: false,
            hide_on_pad_off: false,
            pinned_apps: vec!["web:youtube".into(), "web:netflix".into(), "web:twitch".into(), "web:spotify".into()],
            pad_mouse: HashMap::new(),
        }
    }
}

/// What the player changed about one game.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Meta {
    pub favorite: bool,
    pub hidden: bool,
    /// A cover chosen by the player: a file in Vela's own art folder.
    pub cover: String,
    /// The main colour of that cover, for games that have no other picture.
    pub color: String,
    /// Place on Home among the recent games, counted from 1; 0 follows the most recent.
    pub pin: u32,
    /// Place among the favorites, counted from 1; 0 comes after the ordered ones.
    pub order: u32,
}

impl Meta {
    /// Nothing worth remembering.
    pub fn plain(&self) -> bool {
        !self.favorite && !self.hidden && self.cover.is_empty() && self.pin == 0 && self.order == 0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Session {
    pub id: String,
    /// Unix seconds.
    pub start: u64,
    /// Seconds played. Time with the PC asleep does not count.
    pub secs: u64,
}

pub fn data_dir() -> PathBuf {
    // Handy for development and for a portable copy on a USB drive.
    if let Some(dir) = std::env::var_os("VELA_DATA_DIR") {
        return PathBuf::from(dir);
    }
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Vela")
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = fs::read(path).ok()?;
    let body = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    match serde_json::from_slice(body) {
        Ok(value) => Some(value),
        Err(_) => {
            // Keep the damaged file so nothing is lost for good.
            let _ = fs::copy(path, path.with_extension("broken.json"));
            None
        }
    }
}

/// Writes next to the file and then swaps, so a power cut cannot leave half a file.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(temp, path)
}

pub type Metas = HashMap<String, Meta>;

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_on_home_is_worth_keeping_and_old_files_still_load() {
        let old: Meta = serde_json::from_str(r#"{"favorite":true}"#).unwrap();
        assert_eq!((old.pin, old.order), (0, 0));
        assert!(!Meta { pin: 3, ..Meta::default() }.plain());
        assert!(!Meta { order: 1, ..Meta::default() }.plain());
        assert!(Meta::default().plain());
    }

    #[test]
    fn old_settings_keep_working() {
        let s: Settings = serde_json::from_str(r#"{"theme":"arcade","somethingOld":1}"#).unwrap();
        assert_eq!(s.theme, "arcade");
        assert_eq!(s.layout, "carousel");
        // Settings written before sound packs existed fall back to "auto".
        assert_eq!(s.sound_pack, "auto");
        assert!(s.pad_mouse.is_empty());
    }

    #[test]
    fn pad_mouse_choices_keep_their_app_keys() {
        let s: Settings = serde_json::from_str(r#"{"padMouse":{"app.exe":false,"steam:1":true}}"#).unwrap();
        assert_eq!(s.pad_mouse.get("app.exe"), Some(&false));
        assert_eq!(s.pad_mouse.get("steam:1"), Some(&true));
        assert!(serde_json::to_string(&s).unwrap().contains(r#""padMouse":{"#));
    }

    #[test]
    fn survives_a_damaged_file() {
        let file = std::env::temp_dir().join("vela-store-test.json");
        write_json(&file, &Settings::default()).unwrap();
        assert_eq!(read_json::<Settings>(&file), Some(Settings::default()));
        fs::write(&file, "{ oops").unwrap();
        assert_eq!(read_json::<Settings>(&file), None);
        assert!(file.with_extension("broken.json").is_file());
        let _ = fs::remove_file(file.with_extension("broken.json"));
        let _ = fs::remove_file(file);
    }

    #[test]
    fn sounds_that_are_gone_follow_the_theme() {
        for (old, new) in [("retro", "auto"), ("air", "auto"), ("creamy", "creamy")] {
            assert_eq!(Settings { sound_pack: old.into(), ..Default::default() }.renewed().sound_pack, new);
        }
    }

    #[test]
    fn themes_that_are_gone_turn_into_new_ones() {
        for old in ["bonaccia", "carta", "carbone", "radar"] {
            assert_eq!(Settings { theme: old.into(), ..Default::default() }.renewed().theme, "maestrale");
        }
        assert_eq!(Settings { theme: "grafite".into(), ..Default::default() }.renewed().theme, "nero");
        for current in ["abisso", "tramonto", "notte", "nero", "arte"] {
            assert_eq!(Settings { theme: current.into(), ..Default::default() }.renewed().theme, current);
        }
    }
}
