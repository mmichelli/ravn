//! The sound close by, drawn: some seconds of it, with the playhead in the middle.
use gtk::{gdk, glib, graphene, prelude::*, subclass::prelude::*};
use ravn_core::waves::Waves;
use std::{cell::{Cell, RefCell}, rc::Rc};

/// A bar and the space after it.
const BAR: f64 = 2.0;
const STEP: f64 = 3.0;
/// How many seconds are seen close by: at first, and at the least and the most.
const SPAN: (f64, f64, f64) = (20.0, 4.0, 120.0);

/// What the strip is drawn from.
#[derive(Default)]
pub struct Sound {
    pub waves: RefCell<Waves>, pub now: Cell<f64>, pub duration: Cell<f64>,
    /// The word being said, from and to.
    pub word: Cell<Option<(f64, f64)>>,
}

mod imp {
    use super::*;
    pub struct Strip { pub sound: RefCell<Rc<Sound>>, pub span: Cell<f64> }
    impl Default for Strip { fn default() -> Self { Strip { sound: Default::default(), span: Cell::new(SPAN.0) } } }
    #[glib::object_subclass]
    impl ObjectSubclass for Strip { const NAME: &'static str = "RavnWaves"; type Type = super::Strip; type ParentType = gtk::Widget; }
    impl ObjectImpl for Strip {}
    impl WidgetImpl for Strip {
        fn measure(&self, across: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let n = if across == gtk::Orientation::Horizontal { 60 } else { 32 };
            (n, n, -1, -1)
        }
        fn snapshot(&self, snap: &gtk::Snapshot) {
            let (me, sound) = (self.obj(), self.sound.borrow().clone());
            let (wide, tall, waves) = (me.width() as f64, me.height() as f32, sound.waves.borrow());
            let ink = me.parent().map_or(gdk::RGBA::BLACK, |p| p.color());
            let (accent, quiet, now, word) = (me.color(), ink.with_alpha(0.38), sound.now.get(), sound.word.get());
            let each = self.span.get() / wide * STEP;
            // Each bar is a stretch of the recording that is the same wherever it is drawn, or they would flicker as they pass.
            let first = ((now - self.span.get() / 2.0) / each).floor().max(0.0) as usize;
            for i in first..=((now + self.span.get() / 2.0).min(sound.duration.get()) / each) as usize {
                let (from, to) = (i as f64 * each, (i + 1) as f64 * each);
                let high = (waves.height(from, to) * tall).max(2.0);
                let said = word.is_some_and(|(a, z)| from < z && to > a);
                snap.append_color(if said { &accent } else { &quiet }, &graphene::Rect::new((wide / 2.0 + (from - now) / each * STEP) as f32, (tall - high) / 2.0, BAR as f32, high));
            }
            snap.append_color(&ink, &graphene::Rect::new((wide / 2.0) as f32 - 0.5, 0.0, 1.5, tall));
        }
    }
}
glib::wrapper! { pub struct Strip(ObjectSubclass<imp::Strip>) @extends gtk::Widget; }

impl Strip {
    /// `go` is called with a time the user wants to be at.
    pub fn new(sound: &Rc<Sound>, go: impl Fn(f64) + 'static) -> Strip {
        let s: Strip = glib::Object::builder().property("accessible-role", gtk::AccessibleRole::Presentation).property("css-classes", ["waves"].as_slice()).property("overflow", gtk::Overflow::Hidden).build();
        *s.imp().sound.borrow_mut() = sound.clone();
        s.set_cursor_from_name(Some("pointer"));
        // Click to go there, or take hold of the sound and pull.
        let (drag, began) = (gtk::GestureDrag::new(), Rc::new(Cell::new(0.0)));
        drag.connect_drag_begin(glib::clone!(#[strong] began, #[strong] sound, move |_, _, _| began.set(sound.now.get())));
        let to = glib::clone!(#[weak] s, #[strong] sound, #[upgrade_or] 0.0, move |by: f64| (began.get() - by * s.a_pixel()).clamp(0.0, sound.duration.get()));
        drag.connect_drag_update(glib::clone!(#[weak] s, #[strong] sound, #[strong] to, move |_, x, _| if x.abs() > 4.0 { s.set_cursor_from_name(Some("grabbing")); sound.now.set(to(x)); sound.word.set(None); s.queue_draw() }));
        drag.connect_drag_end(glib::clone!(#[weak] s, #[strong] sound, move |g, x, _| {
            s.set_cursor_from_name(Some("pointer"));
            let at = g.start_point().map_or(0.0, |p| p.0);
            go(if x.abs() > 4.0 { to(x) } else { (sound.now.get() + (at - s.width() as f64 / 2.0) * s.a_pixel()).clamp(0.0, sound.duration.get()) });
        }));
        s.add_controller(drag);
        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        wheel.connect_scroll(glib::clone!(#[weak] s, #[upgrade_or] glib::Propagation::Proceed, move |_, _, y| {
            s.imp().span.set((s.imp().span.get() * 1.15_f64.powf(y)).clamp(SPAN.1, SPAN.2));
            s.queue_draw();
            glib::Propagation::Stop
        }));
        s.add_controller(wheel);
        s
    }
    /// How many seconds a pixel is.
    fn a_pixel(&self) -> f64 { self.imp().span.get() / self.width().max(1) as f64 }
}
