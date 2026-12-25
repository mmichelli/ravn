//! What the user has chosen, and what they had open.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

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
    /// A click in the text goes there in the recording.
    pub click_goes: bool,
    /// Show the picture of a recording that has one.
    pub video: bool,
    /// Whether it has its subtitles on it.
    pub subtitles: bool,
    /// Whose keys the text is edited with.
    pub keys: crate::hands::Keys,
    /// How the last transcript was set, for the next new one.
    pub dress: crate::look::Dress,
    /// Transcripts, the latest first.
    #[serde(with = "crate::path_text::all")]
    pub recent: Vec<PathBuf>,
}
impl Default for Settings {
    fn default() -> Self { Settings { computer_colours: false, step_back: 1.5, languages: Vec::new(), speed: 1.0, click_goes: true, video: true, subtitles: true, keys: Default::default(), dress: Default::default(), recent: Vec::new() } }
}

impl Settings {
    /// From the folder Ravn keeps its own things in.
    pub fn load(dir: &Path) -> Settings { std::fs::read(dir.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    pub fn change(dir: &Path, what: impl FnOnce(&mut Settings)) {
        let mut s = Settings::load(dir);
        what(&mut s);
        let _ = std::fs::create_dir_all(dir);
        let _ = crate::write_atomic(&dir.join("settings.json"), &serde_json::to_vec_pretty(&s).expect("settings can be written"));
    }
    pub fn opened(dir: &Path, path: &Path) {
        Settings::change(dir, |s| { s.recent.retain(|p| p != path); s.recent.insert(0, path.into()); s.recent.truncate(20) });
    }
}
