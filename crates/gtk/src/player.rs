//! Playing the recording: from any moment, at any speed, with the voices at their own pitch.
use gst::prelude::*;
use std::{cell::Cell, path::Path, rc::Rc};

pub struct Player { bin: gst::Element, playing: Cell<bool>,
    /// Where it is on its way to: until it is there it still tells the time it left.
    aimed: Rc<Cell<Option<f64>>>, speed: Cell<f64>, watch: std::cell::RefCell<Option<gst::bus::BusWatchGuard>> }

impl Player {
    pub fn new() -> Option<Player> {
        let bin = gst::ElementFactory::make("playbin").build().ok()?;
        // Faster or slower without "Mickey Mouse".
        if let Ok(tempo) = gst::ElementFactory::make("scaletempo").build() { bin.set_property("audio-filter", &tempo) }
        // Sound only: a film's picture is not decoded.
        bin.set_property_from_str("flags", "audio+soft-volume");
        Some(Player { bin, playing: Cell::new(false), aimed: Rc::default(), speed: Cell::new(1.0), watch: Default::default() })
    }

    /// Load a recording.  `ended` is called when it has been played to the end, or cannot be played.
    pub fn open(&self, file: &Path, ended: impl Fn(bool) + 'static) {
        let _ = self.bin.set_state(gst::State::Null);
        self.playing.set(false);
        self.bin.set_property("uri", gtk::gio::prelude::FileExt::uri(&gtk::gio::File::for_path(file)).as_str());
        let aimed = self.aimed.clone();
        aimed.set(None);
        let watch = self.bin.bus().and_then(|b| b.add_watch_local(move |_, m| {
            match m.view() { gst::MessageView::Eos(_) => ended(true), gst::MessageView::Error(_) => ended(false), gst::MessageView::AsyncDone(_) => aimed.set(None), _ => {} }
            gtk::glib::ControlFlow::Continue
        }).ok());
        *self.watch.borrow_mut() = watch;
        let _ = self.bin.set_state(gst::State::Paused);
    }
    pub fn is_playing(&self) -> bool { self.playing.get() }
    pub fn time(&self) -> f64 { self.aimed.get().unwrap_or_else(|| self.bin.query_position::<gst::ClockTime>().map_or(0.0, |t| t.nseconds() as f64 / 1e9)) }
    pub fn speed(&self) -> f64 { self.speed.get() }

    pub fn seek(&self, to: f64) {
        // A seek asked for before the file is ready is lost: wait for it, though not for long.
        let _ = self.bin.state(gst::ClockTime::from_mseconds(400));
        self.aimed.set(Some(to.max(0.0)));
        let to = gst::ClockTime::from_nseconds((to.max(0.0) * 1e9) as u64);
        let sent = self.bin.seek(self.speed.get(), gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE, gst::SeekType::Set, to, gst::SeekType::None, gst::ClockTime::NONE);
        if sent.is_err() { self.aimed.set(None) }
    }
    pub fn play(&self) { self.playing.set(true); let _ = self.bin.set_state(gst::State::Playing); }
    pub fn pause(&self) { self.playing.set(false); let _ = self.bin.set_state(gst::State::Paused); }
    pub fn set_speed(&self, speed: f64) {
        let at = self.time();
        self.speed.set(speed.clamp(0.5, 2.0));
        self.seek(at);
    }
    pub fn close(&self) { self.playing.set(false); let _ = self.bin.set_state(gst::State::Null); }
}
impl Drop for Player { fn drop(&mut self) { let _ = self.bin.set_state(gst::State::Null); } }
