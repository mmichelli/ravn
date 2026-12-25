//! Where Ravn keeps its own things on Linux.
use gtk::glib;
use std::path::{Path, PathBuf};

pub fn data() -> PathBuf { std::env::var_os("RAVN_DATA").map(PathBuf::from).unwrap_or_else(|| glib::user_data_dir().join("ravn")) }

pub struct Settings;
impl Settings {
    pub fn load() -> ravn_core::settings::Settings { ravn_core::settings::Settings::load(&data()) }
    pub fn change(what: impl FnOnce(&mut ravn_core::settings::Settings)) { ravn_core::settings::Settings::change(&data(), what) }
    pub fn opened(path: &Path) { ravn_core::settings::Settings::opened(&data(), path) }
}
