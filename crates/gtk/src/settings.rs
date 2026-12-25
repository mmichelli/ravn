//! What the user has chosen, and what they had open.
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The desktop's colours in place of Ravn's own.
    pub computer_colours: bool,
    /// How far playing steps back when it is stopped, in seconds.
    pub step_back: f64,
    /// The languages spoken in the last recording, for the next one.
    pub languages: Vec<String>,
    pub speed: f64,
    /// Transcripts, the latest first.
    pub recent: Vec<PathBuf>,
}
impl Default for Settings {
    fn default() -> Self { Settings { computer_colours: false, step_back: 1.5, languages: Vec::new(), speed: 1.0, recent: Vec::new() } }
}

pub fn data() -> PathBuf { std::env::var_os("RAVN_DATA").map(PathBuf::from).unwrap_or_else(|| glib::user_data_dir().join("ravn")) }

impl Settings {
    pub fn load() -> Settings { std::fs::read(data().join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    pub fn change(what: impl FnOnce(&mut Settings)) {
        let mut s = Settings::load();
        what(&mut s);
        let _ = std::fs::create_dir_all(data());
        let _ = ravn_core::write_atomic(&data().join("settings.json"), &serde_json::to_vec_pretty(&s).expect("settings can be written"));
    }
    pub fn opened(path: &std::path::Path) {
        Settings::change(|s| { s.recent.retain(|p| p != path); s.recent.insert(0, path.into()); s.recent.truncate(20) });
    }
}
