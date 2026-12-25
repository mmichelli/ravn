//! The Linux app: GTK 4 and libadwaita.
mod colours;
mod commands;
mod margin;
mod player;
mod settings;
mod waves;
mod window;

use adw::prelude::*;
use gtk::{gdk, gio, glib};
use ravn_core::words;

pub const ID: &str = "no.michelli.Ravn";

fn main() -> glib::ExitCode {
    let data = settings::data();
    words::set(&data, &words::choose(&data, "", &words::system()));
    let _ = gst::init();
    let app = adw::Application::builder().application_id(ID).flags(gio::ApplicationFlags::HANDLES_OPEN).build();
    app.connect_startup(|app| {
        let Some(display) = gdk::Display::default() else { return };
        let css = gtk::CssProvider::new();
        css.load_from_string(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        colours::follow(&display);
        commands::follow(app);
    });
    app.connect_activate(|app| if let Some(w) = app.active_window() { w.present() } else { window::Win::new(app).win.present() });
    app.connect_open(|app, files, _| for f in files {
        let w = window::Win::new(app);
        w.win.present();
        if let Some(p) = f.path() { w.open(&p) }
    });
    app.run()
}
