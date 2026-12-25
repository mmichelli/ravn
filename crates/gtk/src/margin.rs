//! The margin beside the text: who is speaking, and when.  It is drawn, and only for the lines on
//! screen, so ten hours of transcript cost no more than ten minutes.
use gtk::{gdk, glib, graphene, pango, prelude::*, subclass::prelude::*};
use std::cell::RefCell;

pub const WIDTH: i32 = 176;

/// What stands beside a line.
#[derive(Clone, Default)]
pub struct Beside { pub name: String, pub colour: usize, pub time: String, pub checked: bool }

/// Colours for people, told apart in light and in dark, and by those who mix up red and green.
const PEOPLE: [[&str; 2]; 6] = [["#2F63B0", "#8FB1EA"], ["#9A4A12", "#E8A667"], ["#1B7461", "#6CCDB4"], ["#B0342C", "#F2958C"], ["#7A6200", "#D9C24F"], ["#4F5B6B", "#B4BECB"]];

pub fn colour(person: usize, dark: bool) -> gdk::RGBA { gdk::RGBA::parse(PEOPLE[person % PEOPLE.len()][usize::from(dark)]).expect("they are written above") }

mod imp {
    use super::*;
    #[derive(Default)]
    pub struct Margin { pub view: glib::WeakRef<gtk::TextView>, pub beside: RefCell<Option<Box<dyn Fn(usize) -> Option<Beside>>>> }
    #[glib::object_subclass]
    impl ObjectSubclass for Margin { const NAME: &'static str = "RavnMargin"; type Type = super::Margin; type ParentType = gtk::Widget; }
    impl ObjectImpl for Margin {}
    impl WidgetImpl for Margin {
        fn measure(&self, across: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) { if across == gtk::Orientation::Horizontal { (WIDTH, WIDTH, -1, -1) } else { (0, 0, -1, -1) } }
        fn snapshot(&self, snap: &gtk::Snapshot) {
            let (Some(view), beside) = (self.view.upgrade(), self.beside.borrow()) else { return };
            let Some(beside) = beside.as_ref() else { return };
            let me = self.obj();
            let (seen, dark) = (view.visible_rect(), adw::StyleManager::default().is_dark());
            let (ink, height) = (view.color(), me.height());
            let muted = gdk::RGBA::new(ink.red(), ink.green(), ink.blue(), 0.62);
            let (mut line, _) = view.line_at_y(seen.y());
            loop {
                let (top, tall) = view.line_yrange(&line);
                // Not measured yet, so that all that follows seems to be in sight.  The margin is drawn again when it is.
                if tall == 0 { break }
                let (_, y) = view.buffer_to_window_coords(gtk::TextWindowType::Left, 0, top);
                if y > height { break }
                if let Some(b) = beside(line.line() as usize) {
                    // On the line the words stand on.
                    let first = view.iter_location(&line);
                    let (_, row) = view.buffer_to_window_coords(gtk::TextWindowType::Left, 0, first.y());
                    let foot = row as f32 + first.height() as f32 * 0.76;
                    let write = |text: &str, x: f32, colour: &gdk::RGBA, bold: bool, wide: i32| {
                        let l = me.create_pango_layout(Some(text));
                        let mut font = me.pango_context().font_description().unwrap_or_default();
                        font.set_weight(if bold { pango::Weight::Semibold } else { pango::Weight::Normal });
                        l.set_font_description(Some(&font));
                        l.set_width(wide * pango::SCALE);
                        l.set_ellipsize(pango::EllipsizeMode::End);
                        snap.save();
                        snap.translate(&graphene::Point::new(x, foot - l.baseline() as f32 / pango::SCALE as f32));
                        snap.append_layout(&l, colour);
                        snap.restore();
                    };
                    write(&b.time, 14.0, &muted, false, 58);
                    if !b.name.is_empty() {
                        let c = colour(b.colour, dark);
                        write(&b.name, 72.0, &c, true, WIDTH - 72 - 10);
                    }
                    // A quiet line beside what has been checked.
                    if b.checked { snap.append_color(&muted.with_alpha(0.35), &graphene::Rect::new(3.0, y as f32, 3.0, tall as f32)) }
                }
                if !line.forward_line() { break }
            }
        }
    }
}
glib::wrapper! { pub struct Margin(ObjectSubclass<imp::Margin>) @extends gtk::Widget; }

impl Margin {
    pub fn beside(view: &gtk::TextView, says: impl Fn(usize) -> Option<Beside> + 'static) -> Margin {
        let m: Margin = glib::Object::builder().build();
        m.imp().view.set(Some(view));
        *m.imp().beside.borrow_mut() = Some(Box::new(says));
        m.add_css_class("margin");
        m.set_cursor_from_name(Some("pointer"));
        view.set_gutter(gtk::TextWindowType::Left, Some(&m));
        // The margin moves with the text, whichever way that is scrolled.
        let follow = |v: &gtk::TextView, m: &Margin| if let Some(a) = v.vadjustment() { a.connect_value_changed(glib::clone!(#[weak] m, move |_| m.queue_draw())); };
        follow(view, &m);
        view.connect_vadjustment_notify(glib::clone!(#[weak] m, move |v| follow(v, &m)));
        m
    }
}
