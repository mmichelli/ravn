//! Playing the recording: from any moment, at any speed, with the voices at their own pitch, and its picture when it has one.
use gst::prelude::*;
use gtk::{gdk, glib};
use std::{cell::{Cell, RefCell}, path::Path, rc::Rc, sync::{Arc, Mutex}, time::{Duration, Instant}};

/// No larger than this is a picture made: it is there to see who speaks, also on an old machine.
const PICTURE: &str = "video/x-raw,format=BGRx,width=[16,854],height=[16,480],pixel-aspect-ratio=1/1";

type Frame = (i32, i32, glib::Bytes);

pub struct Player { bin: gst::Element, going: Rc<Going>, playing: Cell<bool>, watch: RefCell<Option<gst::bus::BusWatchGuard>>,
    /// The newest picture that has not been shown.
    frame: Arc<Mutex<Option<Frame>>>, shown: async_channel::Receiver<()>, video: bool }

/// Going to a moment.  One at a time: when many are asked for, as when somebody drags, only the last is gone to.
struct Going { bin: gst::glib::WeakRef<gst::Element>, speed: Cell<f64>,
    /// Where it is on its way to: until it is there it still tells the time it left.
    aimed: Cell<Option<f64>>,
    /// Since when it is busy opening the file or going somewhere, and where to go after that.
    busy: Cell<Option<Instant>>, next: Cell<Option<f64>> }

impl Going {
    fn to(&self, to: f64) {
        self.aimed.set(Some(to));
        // One that never says it has arrived does not stop the next.
        if self.busy.get().is_some_and(|b| b.elapsed() < Duration::from_secs(3)) { return self.next.set(Some(to)) }
        let Some(bin) = self.bin.upgrade() else { return };
        self.next.set(None);
        let at = gst::ClockTime::from_nseconds((to * 1e9) as u64);
        let sent = bin.seek(self.speed.get(), gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE, gst::SeekType::Set, at, gst::SeekType::None, gst::ClockTime::NONE);
        if sent.is_ok() { self.busy.set(Some(Instant::now())) } else { self.aimed.set(None) }
    }
    fn there(&self) {
        self.busy.set(None);
        match self.next.take() { Some(to) => self.to(to), None => self.aimed.set(None) }
    }
}

impl Player {
    pub fn new() -> Option<Player> {
        let bin = gst::ElementFactory::make("playbin").build().ok()?;
        // Faster or slower without "Mickey Mouse".
        if let Ok(tempo) = gst::ElementFactory::make("scaletempo").build() { bin.set_property("audio-filter", &tempo) }
        let (frame, (tell, shown)) = (Arc::<Mutex<Option<Frame>>>::default(), async_channel::bounded(1));
        let sink = gst::parse::bin_from_description(&format!("videoconvert ! videoscale ! {PICTURE} ! appsink name=out sync=true drop=true max-buffers=1 qos=true"), true).ok();
        if let Some(sink) = &sink {
            let show = { let frame = frame.clone(); move |sample: Option<gst::Sample>| {
                if let Some(f) = sample.and_then(|s| picture(&s)) { *frame.lock().expect("nothing fails while it is held") = Some(f); let _ = tell.try_send(()); }
                Ok(gst::FlowSuccess::Ok)
            } };
            let still = show.clone();
            if let Some(out) = sink.by_name("out").and_downcast::<gst_app::AppSink>() {
                out.set_callbacks(gst_app::AppSinkCallbacks::builder().new_sample(move |s| show(s.pull_sample().ok())).new_preroll(move |s| still(s.pull_preroll().ok())).build());
            }
            bin.set_property("video-sink", sink);
        }
        let going = Rc::new(Going { bin: bin.downgrade(), speed: Cell::new(1.0), aimed: Cell::new(None), busy: Cell::new(None), next: Cell::new(None) });
        Some(Player { bin, going, playing: Cell::new(false), watch: Default::default(), frame, shown, video: sink.is_some() })
    }

    /// Load a recording, with its picture or only the sound: a picture nobody looks at is not decoded.
    /// `ended` is called when it has been played to the end, or cannot be played.
    pub fn open(&self, file: &Path, picture: bool, ended: impl Fn(bool) + 'static) {
        let _ = self.bin.set_state(gst::State::Null);
        self.playing.set(false);
        self.bin.set_property_from_str("flags", if picture && self.video { "audio+video+soft-volume" } else { "audio+soft-volume" });
        self.bin.set_property("uri", gtk::gio::prelude::FileExt::uri(&gtk::gio::File::for_path(file)).as_str());
        self.going.aimed.set(None);
        self.going.next.set(None);
        self.going.busy.set(Some(Instant::now()));
        let going = self.going.clone();
        let watch = self.bin.bus().and_then(|b| b.add_watch_local(move |_, m| {
            match m.view() { gst::MessageView::Eos(_) => ended(true), gst::MessageView::Error(_) => ended(false), gst::MessageView::AsyncDone(_) => going.there(), _ => {} }
            glib::ControlFlow::Continue
        }).ok());
        *self.watch.borrow_mut() = watch;
        *self.frame.lock().expect("nothing fails while it is held") = None;
        let _ = self.bin.set_state(gst::State::Paused);
    }
    /// Told each time there is a new picture to take.
    pub fn pictures(&self) -> async_channel::Receiver<()> { self.shown.clone() }
    pub fn picture(&self) -> Option<gdk::MemoryTexture> {
        let (w, h, bytes) = self.frame.lock().expect("nothing fails while it is held").take()?;
        Some(gdk::MemoryTexture::new(w, h, gdk::MemoryFormat::B8g8r8x8, &bytes, w as usize * 4))
    }
    pub fn is_playing(&self) -> bool { self.playing.get() }
    pub fn time(&self) -> f64 { self.going.aimed.get().unwrap_or_else(|| self.bin.query_position::<gst::ClockTime>().map_or(0.0, |t| t.nseconds() as f64 / 1e9)) }
    pub fn speed(&self) -> f64 { self.going.speed.get() }

    pub fn seek(&self, to: f64) { self.going.to(to.max(0.0)) }
    pub fn play(&self) { self.playing.set(true); let _ = self.bin.set_state(gst::State::Playing); }
    pub fn pause(&self) { self.playing.set(false); let _ = self.bin.set_state(gst::State::Paused); }
    pub fn set_speed(&self, speed: f64) {
        let at = self.time();
        self.going.speed.set(speed.clamp(0.5, 2.0));
        self.seek(at);
    }
    pub fn close(&self) { self.playing.set(false); let _ = self.bin.set_state(gst::State::Null); }
}
impl Drop for Player { fn drop(&mut self) { let _ = self.bin.set_state(gst::State::Null); } }

fn picture(s: &gst::Sample) -> Option<Frame> {
    let caps = s.caps()?.structure(0)?;
    let (w, h) = (caps.get::<i32>("width").ok()?, caps.get::<i32>("height").ok()?);
    let map = s.buffer()?.map_readable().ok()?;
    (map.len() >= w as usize * h as usize * 4).then(|| (w, h, glib::Bytes::from(map.as_slice())))
}
