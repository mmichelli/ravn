//! The window: a start page, and the transcript with what plays it.
//!
//! The text view shows what `ravn_core::Doc` holds, and nothing else changes it: what is typed is
//! stopped on its way in, given to the document, and what the document says has changed is put on screen.

use crate::{margin::{Beside, Margin}, player::Player, settings::{data, Settings}, waves::{Sound, Strip}};
use adw::prelude::*;
use gtk::{gdk, gio, glib, pango};
use ravn_core::{clock, engine::{Event, Why}, export, find, import, models, project::{Error, MEDIA}, saver::{self, Saver}, versions, voices::{self, Voices}, words::{self, fill, t}, Change, Project};
use std::{cell::{Cell, RefCell}, io::{BufRead, BufReader}, path::{Path, PathBuf}, process::{Child, Command, Stdio}, rc::Rc, time::Duration};

fn models_dir() -> PathBuf { std::env::var_os("RAVN_MODELS").map_or_else(|| data().join("models"), PathBuf::from) }
fn engine() -> Command {
    Command::new(std::env::var_os("RAVN_ENGINE").map(PathBuf::from).or_else(|| Some(std::env::current_exe().ok()?.with_file_name("ravn-engine"))).unwrap_or_default())
}
use crate::commands;
use ravn_core::{hands::{Do, Hands, Keys}, keys::Key, look::{Dress, Font, Style}};
use find::DOUBT;

pub struct Open { pub project: Project, pub saver: Saver, recording: PathBuf }

pub struct Win {
    pub win: adw::ApplicationWindow,
    me: std::rc::Weak<Win>,
    toasts: adw::ToastOverlay, stack: gtk::Stack, title: adw::WindowTitle, recent: gtk::ListBox, banner: adw::Banner,
    view: gtk::TextView, margin: Margin, scroll: gtk::ScrolledWindow, follow_btn: gtk::Revealer,
    play: gtk::Button, time: gtk::Label, place: gtk::Scale, length: gtk::Label, speed: gtk::Label, doubt: gtk::Button, progress: gtk::ProgressBar,
    find_bar: gtk::SearchBar, find_text: gtk::SearchEntry, with: gtk::Entry, count: gtk::Label, with_row: gtk::Box, whole: gtk::ToggleButton,
    /// Other spellings of what is looked for, and those the user has taken along.
    also: gtk::Box, taken_along: RefCell<Vec<String>>,
    open: RefCell<Option<Open>>, player: Option<Player>, engine: RefCell<Option<Child>>, run: Cell<u32>,
    /// Set while the screen is being changed to what the document says.
    applying: Cell<bool>, moving: Cell<bool>, following: Cell<bool>, said: Cell<Option<(usize, usize)>>, closing: Cell<bool>, typed_over: Cell<Option<usize>>,
    /// The sound as waves, the strip they are drawn on, and who reads the outline.
    sound: Rc<Sound>, strip: std::cell::OnceCell<Strip>,
    /// All that is found, and a count of the changes made while it is shown.
    found: RefCell<Vec<(usize, usize)>>, typed: Cell<u32>,
    /// Where in the text they are marked: around what is in sight.
    marked: Cell<(usize, usize)>, outline: RefCell<Option<Child>>, reading: Cell<u32>,
    /// The models Elg has have been looked at.
    taken: Cell<bool>,
    /// What was last said about a recording that cannot be played: said once, however often play is pressed.
    unplayable: RefCell<Option<adw::Toast>>,
    /// The words heard so far, while Ravn listens for the times of a text there is and not to write one.
    fitting: RefCell<Option<Vec<(String, f64, f64)>>>,
    /// The picture, in a frame of its shape, beside the text or above it.
    film: gtk::Picture,
    /// The subtitle on the picture: whose turn it is, where it is being dragged to, the times it is for, and how high the picture was.
    subtitle: gtk::Label, shown: Cell<Option<usize>>, dragged: Cell<Option<u8>>, until: Cell<(f64, f64)>, tall: Cell<i32>,
    frame: gtk::AspectFrame, beside: gtk::Paned,
    /// Moving the times, and what it says to do next.
    timing: gtk::Revealer, tie: gtk::Label,
    /// `picked` styles what is selected, and is there while something is; `style` is for the whole text.  All that stands low in the window is in `below`.
    picked: gtk::Revealer, style: gtk::Revealer, sized: gtk::Label, fonts: [gtk::ToggleButton; 3], aparts: [gtk::ToggleButton; 3], dress: gtk::CssProvider, below: gtk::Box,
    /// When lines were last measured, whether something waits for them to settle, and how many more times it may.
    laid: Cell<Option<std::time::Instant>>, waiting: Cell<bool>, chase: Cell<u8>,
    /// Editing with the keys, and where the cursor last came to rest.
    hands: RefCell<Hands>, stood: Cell<usize>,
    /// Whether what is on the clipboard was put there by the hands.
    ours: Cell<bool>, copying: Cell<bool>,
    /// Whether whole words are looked for only because of the word that is looked for now.
    only_this: Cell<bool>,
    /// How many doubtful words there are, and whether the window is too narrow to say so.
    doubts: Cell<usize>, narrow: Cell<bool>,
    /// The letter that wears Vim's cursor.
    blocked: Cell<(i32, i32)>,
    /// Where the pointer was pressed in the text, until it is let go.
    pressed: Cell<Option<(f64, f64)>>,
}

fn button(icon: &str, tip: &str, action: &str) -> gtk::Button {
    let b = gtk::Button::builder().icon_name(icon).tooltip_text(t(tip)).action_name(format!("win.{action}")).build();
    if let Some(a) = ravn_core::keys::ACTIONS.iter().find(|a| a.id == action) { commands::show_key(&b, a.id, t(tip)) }
    b
}

/// How long the text has to have kept still.
const SETTLED: Duration = Duration::from_millis(60);
/// Ten hours are measured in a second or two, and in some more on an old machine.
const CHASE: u8 = 250;

/// What stands above the bar.
fn card(rows: &[&gtk::Widget]) -> gtk::Box {
    let c = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).css_classes(["floatbar", "card-above"]).margin_top(12).margin_start(2).margin_end(2).margin_bottom(2).build();
    for r in rows { c.append(*r) }
    c
}

impl Win {
    pub fn new(app: &adw::Application) -> Rc<Win> {
        let view = gtk::TextView::builder().wrap_mode(gtk::WrapMode::WordChar).css_classes(["transcript"]).pixels_above_lines(7).pixels_below_lines(7)
            .left_margin(6).right_margin(28).top_margin(20).bottom_margin(260).build();
        view.buffer().set_enable_undo(false);
        view.update_property(&[gtk::accessible::Property::Label(&t("Transcript"))]);
        // Under what is looked for and what is said, whose colours go over them.
        for style in Style::ALL {
            let tag = gtk::TextTag::new(Some(style.id()));
            match style { Style::Bold => tag.set_weight(700), Style::Italic => tag.set_style(pango::Style::Italic), Style::Underline => tag.set_underline(pango::Underline::Single), _ => {} }
            view.buffer().tag_table().add(&tag);
        }
        for (name, set) in [("match", 0), ("doubt", 1), ("said", 2), ("now", 3), ("block", 4)] {
            let tag = gtk::TextTag::new(Some(name));
            if set == 1 { tag.set_underline(pango::Underline::Error); tag.set_underline_rgba(Some(&gdk::RGBA::new(0.80, 0.55, 0.15, 0.9))) }
            view.buffer().tag_table().add(&tag);
        }
        let scroll = gtk::ScrolledWindow::builder().child(&view).hexpand(true).vexpand(true).build();
        let app_win = adw::ApplicationWindow::builder().application(app).default_width(1000).default_height(760).width_request(480).height_request(360).title("Ravn").build();

        Rc::new_cyclic(|me: &std::rc::Weak<Win>| {
            let weak = me.clone();
            let margin = Margin::beside(&view, move |line| {
                let w = weak.upgrade()?;
                let open = w.open.try_borrow().ok()?;
                let p = &open.as_ref()?.project;
                let turn = p.doc.turns.get(line)?;
                let same = line > 0 && p.doc.turns[line - 1].speaker == turn.speaker;
                let name = turn.speaker.filter(|_| !same).and_then(|s| p.doc.speakers.get(s)).map(|s| s.name.clone()).unwrap_or_default();
                Some(Beside { name, colour: turn.speaker.unwrap_or(0), time: if p.untimed { String::new() } else { clock(turn.starts()) }, checked: p.checked > 0.0 && turn.ends() <= p.checked + 0.01 })
            });
            let w = Win { win: app_win, me: me.clone(), toasts: adw::ToastOverlay::new(), stack: gtk::Stack::new(), title: adw::WindowTitle::new("Ravn", ""),
                recent: gtk::ListBox::builder().css_classes(["boxed-list", "recent"]).selection_mode(gtk::SelectionMode::None).build(), banner: adw::Banner::new(""),
                view, margin, scroll, follow_btn: gtk::Revealer::builder().transition_type(gtk::RevealerTransitionType::SlideUp).halign(gtk::Align::Center).valign(gtk::Align::End).css_classes(["follow"]).build(),
                play: button("media-playback-start-symbolic", "Play (Tab)", "play"), time: gtk::Label::builder().css_classes(["time"]).label("0:00").width_chars(7).build(),
                place: gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 0.1), length: gtk::Label::builder().css_classes(["time", "quiet"]).build(),
                speed: gtk::Label::builder().css_classes(["time"]).width_chars(5).build(),
                doubt: gtk::Button::builder().css_classes(["chip"]).valign(gtk::Align::Center).visible(false).build(),
                progress: gtk::ProgressBar::builder().css_classes(["osd"]).visible(false).build(),
                find_bar: gtk::SearchBar::new(), find_text: gtk::SearchEntry::builder().placeholder_text(t("Find a word, or a time such as 12:34")).hexpand(true).build(), with: gtk::Entry::builder().placeholder_text(t("Replace with")).hexpand(true).build(),
                count: gtk::Label::builder().css_classes(["time", "quiet"]).width_chars(12).build(), with_row: gtk::Box::new(gtk::Orientation::Horizontal, 6),
                also: gtk::Box::builder().spacing(6).visible(false).build(), taken_along: RefCell::default(),
                whole: gtk::ToggleButton::builder().label(t("Whole words")).build(),
                open: RefCell::default(), player: Player::new(), engine: RefCell::default(), run: Cell::new(0),
                applying: Cell::new(false), moving: Cell::new(false), following: Cell::new(true), said: Cell::new(None), closing: Cell::new(false), typed_over: Cell::new(None), taken: Cell::new(false), unplayable: RefCell::new(None),
                sound: Rc::default(), strip: Default::default(), found: Default::default(), typed: Default::default(), marked: Default::default(), outline: RefCell::new(None), reading: Cell::new(0), fitting: RefCell::new(None),
                subtitle: gtk::Label::builder().css_classes(["on-film"]).justify(gtk::Justification::Center).halign(gtk::Align::Center).valign(gtk::Align::End).visible(false).build(), shown: Cell::default(), dragged: Cell::default(), until: Cell::default(), tall: Cell::default(),
                film: gtk::Picture::builder().content_fit(gtk::ContentFit::Contain).css_classes(["film"]).overflow(gtk::Overflow::Hidden).build(),
                frame: gtk::AspectFrame::builder().obey_child(false).ratio(16.0 / 9.0).yalign(0.0).visible(false).build(), beside: gtk::Paned::new(gtk::Orientation::Horizontal),
                timing: gtk::Revealer::builder().transition_type(gtk::RevealerTransitionType::SlideUp).build(), tie: gtk::Label::builder().xalign(1.0).hexpand(true).ellipsize(pango::EllipsizeMode::End).build(),
                picked: gtk::Revealer::builder().transition_type(gtk::RevealerTransitionType::SlideUp).halign(gtk::Align::Center).build(), style: gtk::Revealer::builder().transition_type(gtk::RevealerTransitionType::SlideUp).build(), sized: gtk::Label::builder().css_classes(["time"]).width_chars(3).build(),
                fonts: ["Sans", "Serif", "Mono"].map(|l| gtk::ToggleButton::builder().label(t(l)).focus_on_click(false).build()), aparts: ["Tight", "Normal", "Loose"].map(|l| gtk::ToggleButton::builder().label(t(l)).focus_on_click(false).build()),
                hands: Default::default(), stood: Cell::default(), ours: Cell::default(), copying: Cell::default(), only_this: Cell::default(), blocked: Cell::default(), doubts: Cell::default(), narrow: Cell::default(), laid: Cell::default(), waiting: Cell::default(), chase: Cell::default(), dress: gtk::CssProvider::new(), below: gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).margin_start(12).margin_end(12).margin_bottom(14).build(), pressed: Cell::new(None) };
            w.build();
            w
        }).started()
    }

    pub fn weak(&self) -> std::rc::Weak<Win> { self.me.clone() }
    /// Do something with the window, for as long as there is one.
    pub fn with<T: 'static>(&self, f: impl Fn(&Rc<Win>, T) + 'static) -> impl Fn(T) + 'static { let w = self.weak(); move |x| if let Some(w) = w.upgrade() { f(&w, x) } }

    fn build(&self) {
        // The start page.
        let start = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(22).valign(gtk::Align::Center).margin_top(24).margin_bottom(36).margin_start(24).margin_end(24).build();
        let drop = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).css_classes(["drop-here"]).build();
        drop.append(&gtk::Label::builder().label(t("Drop a recording or a transcript")).css_classes(["start-title"]).wrap(true).justify(gtk::Justification::Center).build());
        drop.append(&gtk::Label::builder().label(t("Your recordings stay on this computer")).css_classes(["start-text", "quiet"]).wrap(true).max_width_chars(46).justify(gtk::Justification::Center).build());
        // Beside each other, or in a narrow window one above the other.
        let both = gtk::FlowBox::builder().column_spacing(12).row_spacing(10).min_children_per_line(1).max_children_per_line(2).selection_mode(gtk::SelectionMode::None).halign(gtk::Align::Center).margin_top(8).build();
        both.append(&gtk::Button::builder().label(t("Open a recording…")).css_classes(["pill", "suggested-action"]).action_name("win.open").build());
        both.append(&gtk::Button::builder().label(t("Import a transcript…")).css_classes(["pill"]).tooltip_text(t("Word, text, Markdown, subtitles or Whisper's JSON")).action_name("win.import").build());
        let mut each = both.first_child();
        while let Some(c) = each { c.set_focusable(false); c.add_css_class("bare"); each = c.next_sibling() }
        drop.append(&both);
        start.append(&drop);
        start.append(&self.recent);
        let start = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&adw::Clamp::builder().maximum_size(560).child(&start).build()).build();

        // The transcript.
        let over = gtk::Overlay::builder().child(&adw::Clamp::builder().maximum_size(920).tightening_threshold(920).child(&self.scroll).build()).build();
        self.scroll.set_hscrollbar_policy(gtk::PolicyType::Never);
        let follow = gtk::Button::builder().label(t("Back to the sound")).css_classes(["pill", "suggested-action"]).build();
        follow.connect_clicked({ let f = self.with(|w, ()| { w.following.set(true); w.follow_btn.set_reveal_child(false); w.show_said(true) }); move |_| f(()) });
        self.follow_btn.set_child(Some(&follow));
        self.progress.set_valign(gtk::Align::Start);
        over.add_overlay(&self.progress);

        let first = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        for x in [self.find_text.upcast_ref::<gtk::Widget>(), self.count.upcast_ref()] { first.append(x) }
        first.append(&button("go-up-symbolic", "The one before (Shift+Enter)", "find-back"));
        first.append(&button("go-down-symbolic", "The next (Enter)", "find-next"));
        first.append(&self.whole);
        self.with_row.append(&self.with);
        self.with_row.append(&gtk::Button::builder().label(t("Replace")).action_name("win.replace-one").build());
        self.with_row.append(&gtk::Button::builder().label(t("Replace all")).action_name("win.replace-all").build());
        let both = gtk::Box::new(gtk::Orientation::Vertical, 6);
        both.append(&first);
        both.append(&self.also);
        both.append(&self.with_row);
        self.find_bar.set_child(Some(&adw::Clamp::builder().maximum_size(720).child(&both).build()));
        self.find_bar.connect_entry(&self.find_text);

        // The bar: one card low in the window, and above it whatever is asked for.
        let bar = gtk::Box::builder().spacing(6).css_classes(["bar-row"]).build();
        let skips = (button("media-seek-backward-symbolic", "Back 5 seconds", "back"), button("media-seek-forward-symbolic", "Forward 5 seconds", "on"));
        self.play.add_css_class("circular");
        self.play.add_css_class("suggested-action");
        for x in [skips.0.upcast_ref::<gtk::Widget>(), self.play.upcast_ref(), skips.1.upcast_ref(), self.time.upcast_ref()] { bar.append(x) }
        self.place.set_hexpand(true);
        self.place.update_property(&[gtk::accessible::Property::Label(&t("Place in the recording"))]);
        self.place.add_css_class("whole");
        let strip = Strip::new(&self.sound, self.with(|w, to: f64| w.go(to)));
        strip.set_hexpand(true);
        strip.set_valign(gtk::Align::Center);
        let _ = self.strip.set(strip.clone());
        let (slower, faster) = (button("list-remove-symbolic", "Slower", "slower"), button("list-add-symbolic", "Faster", "faster"));
        let checked = button("object-select-symbolic", "Checked to here", "checked");
        let style = gtk::Button::builder().label("Aa").tooltip_text(t("Text style")).action_name("win.style").build();
        for x in [strip.upcast_ref::<gtk::Widget>(), self.length.upcast_ref(), slower.upcast_ref(), self.speed.upcast_ref(), faster.upcast_ref(), checked.upcast_ref(), style.upcast_ref()] { bar.append(x) }
        for b in [&skips.0, &skips.1, &slower, &faster, &checked, &style] { b.add_css_class("flat") }
        for b in [&skips.0, &skips.1, &slower, &faster, &checked, &style, &self.play] { b.set_focus_on_click(false) }
        let card = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["floatbar"]).overflow(gtk::Overflow::Hidden).build();
        card.append(&self.place);
        card.append(&bar);
        let auto = self.build_timing();
        self.build_style();
        self.below.set_valign(gtk::Align::End);
        for x in [self.follow_btn.upcast_ref::<gtk::Widget>(), self.timing.upcast_ref(), self.style.upcast_ref(), self.picked.upcast_ref(), card.upcast_ref()] { self.below.append(x) }
        commands::show_key(&self.doubt, "doubt", t("Next doubtful word"));
        self.doubt.set_action_name(Some("win.doubt"));
        self.film.update_property(&[gtk::accessible::Property::Label(&t("The video"))]);
        self.film.set_cursor_from_name(Some("pointer"));
        let screen = gtk::Overlay::builder().child(&self.film).build();
        // Never wider than the picture, whatever it says.
        screen.add_overlay(&self.subtitle);
        screen.set_measure_overlay(&self.subtitle, false);
        screen.set_clip_overlay(&self.subtitle, true);
        self.subtitle.set_cursor_from_name(Some("grab"));
        let drag = gtk::GestureDrag::new();
        let (w, picture) = (self.weak(), screen.downgrade());
        drag.connect_drag_update(move |g, dx, dy| {
            let (Some(w), Some(picture), Some((x, y))) = (w.upgrade(), picture.upgrade(), g.start_point()) else { return };
            if dx.hypot(dy) < 8.0 && w.dragged.get().is_none() { return }
            let Some(at) = w.subtitle.compute_point(&picture, &gtk::graphene::Point::new((x + dx) as f32, (y + dy) as f32)) else { return };
            // The subtitle moves under the pointer when it goes to a new place, so the pointer is counted from the picture.
            let third = |at: f32, all: i32| ((at * 3.0 / all.max(1) as f32) as i32).clamp(0, 2) as u8;
            let spot = (2 - third(at.y(), picture.height())) * 3 + third(at.x(), picture.width()) + 1;
            w.dragged.set(Some(spot));
            w.stand(spot);
        });
        let f = self.with(|w, ()| match (w.dragged.take(), w.shown.get()) {
            (Some(spot), Some(turn)) => w.put_subtitle(turn, spot),
            _ => w.toggle(),
        });
        drag.connect_drag_end(move |_, _, _| f(()));
        self.subtitle.add_controller(drag);
        self.frame.set_child(Some(&screen));
        over.set_hexpand(true);
        self.beside.set_shrink_start_child(false);
        self.beside.set_shrink_end_child(false);
        self.lay_out(&over, false);
        let whole = gtk::Overlay::builder().child(&self.beside).build();
        whole.add_overlay(&adw::Clamp::builder().maximum_size(760).valign(gtk::Align::End).child(&self.below).build());
        let edit = adw::ToolbarView::builder().content(&whole).build();
        edit.add_top_bar(&self.banner);
        edit.add_top_bar(&self.find_bar);

        self.stack.add_named(&start, Some("start"));
        self.stack.add_named(&edit, Some("edit"));
        self.stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        let head = adw::HeaderBar::builder().title_widget(&self.title).build();
        head.pack_start(&button("document-open-symbolic", "Open a recording or a transcript", "open"));
        head.pack_start(&button("edit-undo-symbolic", "Undo", "undo"));
        head.pack_start(&button("edit-redo-symbolic", "Redo", "redo"));
        let menu = gio::Menu::new();
        for (label, action) in [("Show all commands", "win.palette"), ("Import a transcript…", "win.import"), ("Find and replace", "win.replace"), ("Copy as a quote", "win.quote"), ("Text style", "win.style"), ("Timing", "win.timing"), ("Find the time of each word", "win.fit"), ("Change recording…", "win.another"), ("Show the video", "win.video"), ("Earlier versions", "win.earlier"), ("Settings", "win.settings"), ("Keyboard shortcuts", "win.keys"), ("About Ravn", "win.about")] { menu.append(Some(&t(label)), Some(action)) }
        head.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").tooltip_text(t("Menu")).menu_model(&menu).primary(true).build());
        head.pack_end(&gtk::Button::builder().label(t("Export")).tooltip_text(t("Export")).action_name("win.export").build());
        head.pack_end(&button("edit-find-symbolic", "Find", "find"));
        head.pack_end(&self.doubt);
        let all = adw::ToolbarView::builder().content(&self.stack).build();
        all.add_top_bar(&head);
        self.toasts.set_child(Some(&all));
        self.win.set_content(Some(&self.toasts));
        // A narrow window keeps what has no key everybody knows: the rest is on the keyboard and in the menu.
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MaxWidth, 640.0, adw::LengthUnit::Px));
        for w in [skips.0.upcast_ref::<gtk::Widget>(), skips.1.upcast_ref(), self.length.upcast_ref(), slower.upcast_ref(), faster.upcast_ref(), auto.upcast_ref()] { narrow.add_setter(w, "visible", Some(&false.to_value())) }
        // The last one that fits counts.
        let middle = adw::Breakpoint::new(adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MaxWidth, 900.0, adw::LengthUnit::Px));
        self.win.add_breakpoint(middle);
        self.win.add_breakpoint(narrow.clone());
        let f = self.with(move |w, now: Option<adw::Breakpoint>| {
            w.narrow.set(now.as_ref() == Some(&narrow));
            w.lay_out(&over, now.is_some());
            w.show_doubt();
        });
        self.win.connect_current_breakpoint_notify(move |w| f(w.current_breakpoint()));
    }

    /// Everything that listens to the window, once there is one to listen to.
    /// The picture to the right of the text, or above it where there is no room beside it.
    fn lay_out(&self, text: &gtk::Overlay, above: bool) {
        let p = &self.beside;
        // Taken out and put in again, the text would no longer be typed in.
        let typing = self.view.is_focus();
        p.set_start_child(gtk::Widget::NONE);
        p.set_end_child(gtk::Widget::NONE);
        p.set_orientation(if above { gtk::Orientation::Vertical } else { gtk::Orientation::Horizontal });
        self.frame.set_size_request(if above { -1 } else { 320 }, if above { 150 } else { -1 });
        for (side, set) in [(gtk::prelude::WidgetExt::set_margin_top as fn(&gtk::AspectFrame, i32), 16), (gtk::prelude::WidgetExt::set_margin_end, 16), (gtk::prelude::WidgetExt::set_margin_start, if above { 16 } else { 8 }), (gtk::prelude::WidgetExt::set_margin_bottom, 8)] { side(&self.frame, set) }
        if above { p.set_start_child(Some(&self.frame)); p.set_end_child(Some(text)) } else { p.set_start_child(Some(text)); p.set_end_child(Some(&self.frame)) }
        p.set_resize_start_child(!above);
        p.set_resize_end_child(above);
        // Where the edge was dragged to was for the other way round.
        p.set_property("position-set", false);
        self.fit_film();
        if typing { self.view.grab_focus(); }
    }
    /// Above the text the picture is as high as it is wide enough for, and leaves most of the window to the text.
    fn fit_film(&self) {
        if self.beside.orientation() != gtk::Orientation::Vertical || !self.frame.is_visible() { return }
        let (wide, tall) = (self.win.width() as f32, self.win.height());
        if tall > 0 { self.beside.set_position((((wide - 32.0) / self.frame.ratio()) as i32 + 24).min(tall * 2 / 5).max(174)) }
    }

    /// Gives back what a narrow window has no room for, and has in the menu.
    fn build_timing(&self) -> gtk::Button {
        let now = gtk::Button::builder().label(t("Sync")).css_classes(["suggested-action"]).valign(gtk::Align::Center).action_name("win.said-now").build();
        let shut = gtk::Button::builder().icon_name("window-close-symbolic").tooltip_text(t("Close (Esc)")).css_classes(["flat", "circular"]).valign(gtk::Align::Center).action_name("win.timing").build();
        let by = gtk::Box::builder().css_classes(["linked"]).build();
        for (label, by_ms, tip) in [("−1 s", -1000, "Earlier"), ("−0.1 s", -100, "Earlier"), ("+0.1 s", 100, "Later"), ("+1 s", 1000, "Later")] {
            by.append(&gtk::Button::builder().label(t(label)).tooltip_text(t(tip)).action_name("win.move-times").action_target(&by_ms.to_variant()).build());
        }
        let all = gtk::Button::builder().label(t("Auto-sync")).tooltip_text(t("Find the time of each word")).css_classes(["flat"]).valign(gtk::Align::Center).action_name("win.fit").build();
        now.set_tooltip_text(Some(&t("The word at the cursor is said here")));
        self.tie.add_css_class("quiet");
        let row = gtk::Box::builder().spacing(10).build();
        for x in [now.upcast_ref::<gtk::Widget>(), by.upcast_ref(), all.upcast_ref(), self.tie.upcast_ref(), shut.upcast_ref()] { row.append(x) }
        self.timing.set_child(Some(&card(&[row.upcast_ref()])));
        let keys = gtk::EventControllerKey::new();
        let f = self.with(|w, ()| if w.timing.reveals_child() { w.show_timing(false) });
        keys.connect_key_pressed(move |_, key, _, _| if key == gdk::Key::Escape { f(()); glib::Propagation::Stop } else { glib::Propagation::Proceed });
        self.timing.add_controller(keys);
        all
    }

    fn build_style(&self) {
        let act = |icon: &str, tip: &str, action: &'static str| { let b = button(icon, tip, action); b.set_focus_on_click(false); b.add_css_class("flat"); b };
        let first = gtk::Box::builder().spacing(4).build();
        for (icon, tip, action) in [("format-text-bold-symbolic", "Bold", "bold"), ("format-text-italic-symbolic", "Italic", "italic"), ("format-text-underline-symbolic", "Underline", "underline")] { first.append(&act(icon, tip, action)) }
        for (tip, action) in [("Highlight yellow", "mark-yellow"), ("Highlight green", "mark-green"), ("Highlight blue", "mark-blue")] {
            let b = act("", tip, action);
            b.set_child(Some(&gtk::Box::builder().css_classes(["swatch", action]).valign(gtk::Align::Center).halign(gtk::Align::Center).build()));
            first.append(&b);
        }
        first.append(&act("edit-clear-symbolic", "Clear formatting", "plain"));
        self.picked.set_child(Some(&card(&[first.upcast_ref()])));
        let second = gtk::FlowBox::builder().column_spacing(14).row_spacing(6).max_children_per_line(3).selection_mode(gtk::SelectionMode::None).build();
        let linked = || gtk::Box::builder().css_classes(["linked"]).build();
        let (fonts, aparts, size) = (linked(), linked(), linked());
        for (i, b) in self.fonts.iter().enumerate() {
            b.add_css_class(["sans", "serif", "typewriter"][i]);
            if i > 0 { b.set_group(Some(&self.fonts[0])) }
            let f = self.with(move |w, ()| w.dress(|d| d.font = [Font::Plain, Font::Serif, Font::Typewriter][i]));
            b.connect_clicked(move |_| f(()));
            fonts.append(b);
        }
        for (i, b) in self.aparts.iter().enumerate() {
            if i > 0 { b.set_group(Some(&self.aparts[0])) }
            b.set_tooltip_text(Some(&t("Line spacing")));
            let f = self.with(move |w, ()| w.dress(|d| d.apart = Dress::APART[i]));
            b.connect_clicked(move |_| f(()));
            aparts.append(b);
        }
        for b in [act("list-remove-symbolic", "Smaller text", "smaller").upcast_ref::<gtk::Widget>(), self.sized.upcast_ref(), act("list-add-symbolic", "Larger text", "larger").upcast_ref()] { size.append(b) }
        for x in [&fonts, &size, &aparts] { second.append(x) }
        let mut each = second.first_child();
        while let Some(c) = each { c.set_focusable(false); c.set_halign(gtk::Align::Center); c.add_css_class("bare"); each = c.next_sibling() }
        self.style.set_child(Some(&card(&[second.upcast_ref()])));
        // Only this window's text.
        let name = format!("transcript-{:x}", Rc::as_ptr(&self.sound) as usize);
        self.view.set_widget_name(&name);
        gtk::style_context_add_provider_for_display(&self.view.display(), &self.dress, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    }
    /// Set the whole text otherwise.
    fn dress(&self, f: impl Fn(&mut Dress)) {
        let Some((was, now)) = self.doc(|p| { let was = p.dress; f(&mut p.dress); (was, p.dress) }) else { return };
        if was == now { return }
        Settings::change(|s| s.dress = now);
        self.wear();
        self.touched();
        // What was in sight stays in sight, once the lines are laid out.
        let f = self.with(|w, ()| { let b = w.view.buffer(); w.view.scroll_to_mark(&b.get_insert(), 0.2, false, 0.0, 0.0); });
        glib::timeout_add_local_once(Duration::from_millis(80), move || f(()));
    }
    fn wear(&self) {
        let Some(d) = self.doc(|p| p.dress) else { return };
        let font = match d.font { Font::Plain => "", Font::Serif => "font-family: Georgia, 'Noto Serif', 'DejaVu Serif', serif;", Font::Typewriter => "font-family: monospace;" };
        // GTK counts the distance from the font's own, which is about 1.17.
        self.dress.load_from_string(&format!("#{} {{ {font} font-size: {}rem; line-height: {}; }}", self.view.widget_name(), d.size as f64 / 16.0, d.apart as f64 / 117.0));
        // Asking for the colour has the view take its new style now, and not at the next frame.
        self.view.color();
        self.sized.set_label(&d.size.to_string());
        self.fonts[d.font as usize].set_active(true);
        if let Some(i) = Dress::APART.iter().position(|a| *a == d.apart) { self.aparts[i].set_active(true) }
    }
    /// Style what is selected, or the turn the cursor is in.
    fn give_style(&self, style: Option<Style>) {
        let b = self.view.buffer();
        let at = self.cursor();
        let (from, to) = b.selection_bounds().map_or((at, at), |(a, z)| (a.offset() as usize, z.offset() as usize));
        let Some(c) = self.doc(|p| p.doc.style(from, to, style, at)) else { return };
        if c.looks.is_none() { return }
        // What is selected stays so: one may want it bold and marked.
        self.put(&c);
        self.touched();
    }
    /// How much of the text the bar and the card above it stand over.
    fn covered(&self) -> i32 { self.below.height() + 24 }
    /// Whether the text is still being laid out.  A line that is not measured yet has no height; a few of them, all through the text, tell.
    fn measuring(&self) -> bool {
        let b = self.view.buffer();
        let lines = b.line_count();
        let unmeasured = |i: i32| b.iter_at_line(lines * i / 16).is_some_and(|l| self.view.line_yrange(&l).1 == 0);
        self.laid.get().is_none_or(|at| at.elapsed() < SETTLED) || (0..16).any(unmeasured)
    }
    /// The line being worked on is in sight, and not behind the bar.
    fn keep_in_sight(&self) { self.chase.set(CHASE); self.step_to_cursor() }
    fn step_to_cursor(&self) {
        if self.chase.get() == 0 { return }
        let b = self.view.buffer();
        let (seen, line) = (self.view.visible_rect(), self.view.iter_location(&b.iter_at_mark(&b.get_insert())));
        let bottom = seen.y() + seen.height();
        // While lines are being measured nobody knows where it is: the view goes to where it seems to be, and must go on.
        let measuring = self.measuring();
        let away = line.y() > bottom + 40 || line.y() + line.height() < seen.y();
        if measuring || away {
            if self.waiting.replace(true) { return }
            self.chase.set(self.chase.get() - 1);
            if !measuring { self.view.scroll_mark_onscreen(&b.get_insert()) }
            let f = self.with(|w, ()| { w.waiting.set(false); w.step_to_cursor() });
            glib::timeout_add_local_once(SETTLED, move || f(()));
            return
        }
        self.chase.set(0);
        let hidden = line.y() + line.height() - (bottom - self.covered());
        if hidden > 0 { let a = self.scroll.vadjustment(); a.set_value(a.value() + f64::from(hidden)) }
    }
    /// The people here, in the order of their keys.
    pub fn names(&self) -> Vec<String> { self.doc(|p| p.doc.people().iter().map(|&i| p.doc.speakers[i].name.clone()).collect()).unwrap_or_default() }

    fn started(self: Rc<Win>) -> Rc<Win> {
        let act = |name: &str, f: fn(&Rc<Win>)| {
            let a = gio::SimpleAction::new(name, None);
            let f = self.with(move |w, ()| f(w));
            a.connect_activate(move |_, _| f(()));
            self.win.add_action(&a);
        };
        act("play", |w| w.toggle());
        act("play-here", |w| w.play_from(w.cursor()));
        act("back", |w| w.skip(-5.0));
        act("on", |w| w.skip(5.0));
        act("slower", |w| w.faster(-0.1));
        act("faster", |w| w.faster(0.1));
        act("undo", |w| w.undo(Project::undo));
        act("redo", |w| w.undo(Project::redo));
        act("place-back", |w| w.go_place(false));
        act("place-on", |w| w.go_place(true));
        act("find", |w| w.show_find(false));
        act("replace", |w| w.show_find(true));
        act("find-next", |w| w.go_match(true));
        act("find-back", |w| w.go_match(false));
        act("replace-one", |w| w.replace(false));
        act("replace-all", |w| w.replace(true));
        act("doubt", |w| w.go_doubt(true));
        act("doubt-back", |w| w.go_doubt(false));
        act("checked", |w| w.set_checked(true));
        act("unchecked", |w| w.set_checked(false));
        act("go-on", |w| w.go_unchecked());
        act("settings", |w| w.settings());
        act("export", |w| w.export());
        act("open", |w| w.choose(false));
        act("import", |w| w.choose(true));
        act("fit", |w| w.fit());
        act("quote", |w| w.quote());
        act("earlier", |w| w.earlier());
        act("timing", |w| w.show_timing(!w.timing.reveals_child()));
        act("said-now", |w| w.said_now());
        act("another", |w| w.find_recording());
        let by = gio::SimpleAction::new("move-times", Some(glib::VariantTy::INT32));
        let f = self.with(|w, ms: i32| w.move_times(ms as f64 / 1000.0));
        by.connect_activate(move |_, n| if let Some(n) = n.and_then(|n| n.get::<i32>()) { f(n) });
        self.win.add_action(&by);
        let switch = |name: &str, on: bool, f: Box<dyn Fn(bool)>| {
            let action = gio::SimpleAction::new_stateful(name, None, &on.to_variant());
            action.connect_activate(move |a, _| { let on = !a.state().and_then(|s| s.get::<bool>()).unwrap_or(true); a.set_state(&on.to_variant()); f(on) });
            self.win.add_action(&action);
        };
        let now = Settings::load();
        switch("video", now.video, Box::new(self.with(|w, on: bool| w.show_video(on))));
        switch("subtitles", now.subtitles, Box::new(self.with(|w, on: bool| { Settings::change(|s| s.subtitles = on); w.show_subtitle(true) })));
        act("subtitle-up", |w| w.move_subtitle(0, 1));
        act("subtitle-down", |w| w.move_subtitle(0, -1));
        act("subtitle-left", |w| w.move_subtitle(-1, 0));
        act("subtitle-right", |w| w.move_subtitle(1, 0));
        act("keys", |w| commands::list(w));
        act("keymap", |w| commands::edit(w));
        act("palette", commands::palette);
        act("style", |w| w.show_card(if w.style.reveals_child() { None } else { Some(&w.style) }));
        act("larger", |w| w.dress(|d| *d = d.sized(d.size + 1)));
        act("smaller", |w| w.dress(|d| *d = d.sized(d.size - 1)));
        act("usual-size", |w| w.dress(|d| *d = d.sized(Dress::default().size)));
        act("plain", |w| w.give_style(None));
        for a in ravn_core::keys::ACTIONS {
            let f: Box<dyn Fn(())> = if let Some(keys) = ravn_core::keys::chosen(a.id) { Box::new(self.with(move |w, ()| { commands::choose(keys); w.new_hands() })) }
                else if let Some(style) = Style::of(a.id) { Box::new(self.with(move |w, ()| w.give_style(Some(style)))) }
                else if let Some(n) = ravn_core::keys::speaker(a.id) { Box::new(self.with(move |w, ()| w.give_to(n))) } else { continue };
            let action = gio::SimpleAction::new(a.id, None);
            action.connect_activate(move |_, _| f(()));
            self.win.add_action(&action);
        }
        let tell = gio::SimpleAction::new("tell", Some(glib::VariantTy::STRING));
        let f = self.with(|w, s: String| w.toast(&s));
        tell.connect_activate(move |_, s| if let Some(s) = s.and_then(|s| s.get::<String>()) { f(s) });
        self.win.add_action(&tell);
        commands::listen(&self);
        self.new_hands();
        let w = self.weak();
        self.win.clipboard().connect_changed(move |_| if let Some(w) = w.upgrade() { w.ours.set(w.copying.get()) });
        // Moving with the keys never ends behind the bar.
        let f = Rc::new(self.with(|w, ()| w.keep_in_sight()));
        self.view.connect_closure("move-cursor", true, glib::closure_local!(move |_: gtk::TextView, _: gtk::MovementStep, _: i32, _: bool| { let f = f.clone(); glib::idle_add_local_once(move || f(())); }));
        act("close", |w| w.win.close());
        act("about", |w| adw::AboutDialog::builder().application_name("Ravn").application_icon(crate::ID).version(env!("CARGO_PKG_VERSION")).website("https://ravn.michelli.no")
            .license_type(gtk::License::MitX11).comments(t("Transcribes recordings and lets you correct them, on your own computer.")).build().present(Some(&w.win)));

        // What is typed goes to the document.
        let buffer = self.view.buffer();
        let w = self.weak();
        buffer.connect_insert_text(move |b, at, text| {
            let Some(w) = w.upgrade().filter(|w| !w.applying.get()) else { return };
            b.stop_signal_emission_by_name("insert-text");
            let from = at.offset() as usize;
            w.by_hand(from, 0);
            w.typed(from, 0, text);
            if let Some(steps) = w.typed_over.take() { w.doc(|p| p.doc.one_step_since(&[steps])); }
            *at = b.iter_at_mark(&b.get_insert());
        });
        let w = self.weak();
        buffer.connect_delete_range(move |b, from, to| {
            let Some(w) = w.upgrade().filter(|w| !w.applying.get()) else { return };
            b.stop_signal_emission_by_name("delete-range");
            let (a, z) = (from.offset().min(to.offset()) as usize, from.offset().max(to.offset()) as usize);
            w.by_hand(a, z - a);
            let steps = w.doc(|p| p.doc.steps());
            w.typed(a, z - a, "");
            // What is typed over something selected comes as two changes, with nothing in between.
            w.typed_over.set(steps);
            let f = w.with(|w, ()| w.typed_over.set(None));
            glib::idle_add_local_full(glib::Priority::HIGH, move || { f(()); glib::ControlFlow::Break });
        });
        // Pasting is one change, also over what is selected.
        let w = self.weak();
        self.view.connect_paste_clipboard(move |v| {
            v.stop_signal_emission_by_name("paste-clipboard");
            if let Some(w) = w.upgrade() { w.paste_text() }
        });
        let f = self.with(|w, ()| { w.doc(|p| p.doc.copied()); });
        self.view.connect_copy_clipboard(move |_| f(()));
        let f = self.with(|w, ()| { w.doc(|p| p.doc.copied()); });
        self.view.connect_cut_clipboard(move |_| f(()));
        // The keys that a text view would otherwise take.
        let keys = gtk::EventControllerKey::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
        let w = self.weak();
        keys.connect_key_pressed(move |_, key, _, held| {
            let Some(w) = w.upgrade() else { return glib::Propagation::Proceed };
            let held = held & (gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SHIFT_MASK);
            match key {
                gdk::Key::Tab if held.is_empty() => w.toggle(),
                gdk::Key::Up if held == gdk::ModifierType::CONTROL_MASK => w.go_turn(false),
                gdk::Key::Down if held == gdk::ModifierType::CONTROL_MASK => w.go_turn(true),
                gdk::Key::Return | gdk::Key::KP_Enter if held == gdk::ModifierType::CONTROL_MASK => w.set_checked(true),
                gdk::Key::Escape if w.timing.reveals_child() || w.style.reveals_child() => w.show_card(None),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.view.add_controller(keys);
        // Ctrl and a click plays from the word.
        let click = gtk::GestureClick::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
        let w = self.weak();
        click.connect_pressed(move |g, n, x, y| if let Some(w) = w.upgrade() {
            let held = g.current_event_state();
            if !held.contains(gdk::ModifierType::CONTROL_MASK) {
                w.stop_following();
                // Three clicks take the turn, and not only the line on the screen.
                if n == 3 {
                    g.set_state(gtk::EventSequenceState::Claimed);
                    let b = w.view.buffer();
                    let (mut a, mut z) = (b.iter_at_mark(&b.get_insert()), b.iter_at_mark(&b.get_insert()));
                    a.set_line_offset(0);
                    if !z.ends_line() { z.forward_to_line_end(); }
                    b.select_range(&z, &a);
                    return
                }
                w.pressed.set(g.current_event().and_then(|e| e.position()).filter(|_| n == 1 && !held.contains(gdk::ModifierType::SHIFT_MASK)));
                return
            }
            g.set_state(gtk::EventSequenceState::Claimed);
            let (bx, by) = w.view.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
            if let Some(at) = w.view.iter_at_location(bx, by) { w.view.buffer().place_cursor(&at); w.play_from(at.offset() as usize) }
        });
        self.view.add_controller(click);
        // The buttons on the side of a mouse.
        for (button, on) in [(8, false), (9, true)] {
            let side = gtk::GestureClick::builder().button(button).build();
            let f = self.with(move |w, ()| w.go_place(on));
            side.connect_pressed(move |_, _, _, _| f(()));
            self.view.add_controller(side);
        }
        // A click that selects nothing goes there in the recording.  The view takes the pointer for itself, so its letting go is seen here.
        let up = gtk::EventControllerLegacy::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
        let w = self.weak();
        up.connect_event(move |_, e| {
            if !matches!(e.event_type(), gdk::EventType::ButtonRelease | gdk::EventType::TouchEnd) { return glib::Propagation::Proceed }
            let Some(w) = w.upgrade() else { return glib::Propagation::Proceed };
            if let (Some(a), Some(b)) = (w.pressed.take(), e.position()) {
                // Once the view has done with it: then it is known whether something is selected.
                if (a.0 - b.0).hypot(a.1 - b.1) < 5.0 { let f = w.with(|w, ()| w.go_sentence()); glib::idle_add_local_once(move || f(())); }
            }
            glib::Propagation::Proceed
        });
        self.view.add_controller(up);
        let click = gtk::GestureClick::new();
        let f = self.with(|w, ()| w.toggle());
        click.connect_released(move |_, _, _, _| f(()));
        self.film.add_controller(click);
        if let Some(p) = &self.player {
            let (told, w) = (p.pictures(), self.weak());
            glib::spawn_future_local(async move {
                while told.recv().await.is_ok() {
                    let Some(w) = w.upgrade() else { return };
                    let Some(now) = w.player.as_ref().and_then(Player::picture) else { continue };
                    w.frame.set_ratio(now.width() as f32 / now.height().max(1) as f32); w.fit_film();
                    w.film.set_paintable(Some(&now));
                    if w.tall.replace(w.film.height()) != w.film.height() { w.show_subtitle(true) }
                    if !w.frame.is_visible() { w.frame.set_visible(true); w.allow(); w.show_subtitle(true) }
                }
            });
        }
        let wheel = gtk::EventControllerScroll::builder().flags(gtk::EventControllerScrollFlags::VERTICAL).propagation_phase(gtk::PropagationPhase::Capture).build();
        let f = self.with(|w, ()| { w.chase.set(0); w.stop_following() });
        wheel.connect_scroll(move |_, _, _| { f(()); glib::Propagation::Proceed });
        self.scroll.add_controller(wheel);
        // The margin: who is this?
        let click = gtk::GestureClick::new();
        // Else the text view takes the click for itself.
        click.connect_pressed(|g, _, _, _| { g.set_state(gtk::EventSequenceState::Claimed); });
        let f = self.with(|w, (x, y): (f64, f64)| w.who(x, y));
        click.connect_released(move |_, _, x, y| f((x, y)));
        self.margin.add_controller(click);

        let f = self.with(|w, to: f64| if !w.moving.get() { w.go(to) });
        self.place.connect_value_changed(move |s| f(s.value()));
        let f = self.with(|w, ()| {
            if w.found.borrow().is_empty() { return }
            let (seen, (from, to)) = (w.view.visible_rect(), w.marked.get());
            let at = |y: i32| w.view.line_at_y(y).0.offset() as usize;
            if at(seen.y()) < from || at(seen.y() + seen.height()) > to { w.mark_matches() }
        });
        self.scroll.vadjustment().connect_value_changed(move |_| f(()));
        // Lines that wrap anew move what stands beside them.
        let m = self.margin.clone();
        let w = self.weak();
        self.scroll.vadjustment().connect_changed(move |_| { m.queue_draw(); if let Some(w) = w.upgrade() { w.laid.set(Some(std::time::Instant::now())) } });
        let f = self.with(|w, ()| w.sought());
        self.find_text.connect_search_changed(move |_| f(()));
        let f = self.with(|w, ()| w.go_match(true));
        self.find_text.connect_activate(move |_| f(()));
        let f = self.with(|w, ()| w.go_match(false));
        self.find_text.connect_previous_match(move |_| f(()));
        let f = self.with(|w, ()| w.replace(false));
        self.with.connect_activate(move |_| f(()));
        let f = self.with(|w, ()| w.show_matches(true));
        self.whole.connect_toggled(move |_| f(()));
        let f = self.with(|w, on: bool| if !on { w.show_matches(false); w.view.grab_focus(); w.no_selection_in_vim() });
        self.find_bar.connect_search_mode_enabled_notify(move |b| f(b.is_search_mode()));
        let back = gtk::EventControllerKey::new();
        let w = self.weak();
        back.connect_key_pressed(move |_, key, _, held| match w.upgrade() {
            Some(w) if key == gdk::Key::Tab && !held.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SHIFT_MASK) && w.with_row.is_visible() => { w.with.grab_focus(); glib::Propagation::Stop }
            Some(w) if matches!(key, gdk::Key::Return | gdk::Key::KP_Enter) && held.contains(gdk::ModifierType::SHIFT_MASK) => { w.go_match(false); glib::Propagation::Stop }
            _ => glib::Propagation::Proceed,
        });
        self.find_text.add_controller(back);
        // The match gone to wears its own colour in place of the selection's, until something else is selected.
        let f = self.with(|w, ()| if w.view.has_css_class("at-match") {
            w.view.remove_css_class("at-match");
            let b = w.view.buffer();
            b.remove_tag_by_name("now", &b.start_iter(), &b.end_iter());
        });
        self.view.buffer().connect_mark_set(move |b, _, mark| if *mark == b.get_insert() || *mark == b.selection_bound() { f(()) });

        let f = self.with(|w, ()| if w.hands.borrow().block() && !w.applying.get() { w.show_block() });
        self.view.buffer().connect_mark_set(move |b, _, mark| if *mark == b.get_insert() { f(()) });

        // Once the pointer rests, so that nothing comes and goes while text is being selected.
        let (f, waits) = (Rc::new(self.with(|w, ()| w.pick())), Rc::new(Cell::new(false)));
        self.view.buffer().connect_mark_set(move |b, _, mark| if (*mark == b.get_insert() || *mark == b.selection_bound()) && !waits.replace(true) {
            let (f, waits) = (f.clone(), waits.clone());
            glib::timeout_add_local_once(Duration::from_millis(250), move || { waits.set(false); f(()) });
        });

        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        let w = self.weak();
        drop.connect_drop(move |_, v, _, _| {
            let (Some(w), Ok(files)) = (w.upgrade(), v.get::<gdk::FileList>()) else { return false };
            let Some(path) = files.files().first().and_then(|f| f.path()) else { return false };
            w.open(&path);
            true
        });
        self.win.add_controller(drop);
        let f = self.with(|w, ()| w.finish_or_find());
        self.banner.connect_button_clicked(move |_| f(()));

        // The clock: where the sound is, and saving a second after the last change.
        let w = self.weak();
        glib::timeout_add_local(Duration::from_millis(40), move || match w.upgrade() {
            Some(w) => { if w.player.as_ref().is_some_and(Player::is_playing) { w.show_time(); w.show_said(false) } glib::ControlFlow::Continue }
            None => glib::ControlFlow::Break,
        });
        let w = self.weak();
        glib::timeout_add_local(Duration::from_millis(1000), move || match w.upgrade() { Some(w) => { w.save(); glib::ControlFlow::Continue } None => glib::ControlFlow::Break });
        let w = self.weak();
        self.win.connect_close_request(move |_| w.upgrade().map_or(glib::Propagation::Proceed, |w| w.leave()));
        let style = adw::StyleManager::default();
        let f = self.with(|w, ()| w.colour_tags());
        style.connect_dark_notify(move |_| f(()));
        self.colour_tags();
        self.show_speed();
        self.show_recent();
        self.allow();
        // The window lives as long as GTK's own.
        let mine = RefCell::new(Some(self.clone()));
        self.win.connect_destroy(move |_| { if let Some(w) = mine.take() { w.stop_engine(); if let Some(p) = &w.player { p.close() } } });
        self
    }

    fn colour_tags(&self) {
        let dark = adw::StyleManager::default().is_dark();
        let table = self.view.buffer().tag_table();
        let paint = |tag: &str, light: &str, night: &str| if let (Some(t), Ok(c)) = (table.lookup(tag), gdk::RGBA::parse(if dark { night } else { light })) { t.set_background_rgba(Some(&c)) };
        paint("yellow", "rgba(250,214,60,0.50)", "rgba(230,190,40,0.36)");
        paint("green", "rgba(110,205,130,0.45)", "rgba(80,180,110,0.40)");
        paint("blue", "rgba(110,185,240,0.45)", "rgba(80,150,220,0.42)");
        paint("said", "rgba(138,63,116,0.18)", "rgba(224,163,204,0.30)");
        paint("match", "rgba(224,170,60,0.38)", "rgba(224,170,60,0.34)");
        paint("now", "rgba(224,150,30,0.80)", "rgba(224,150,30,0.70)");
        paint("block", "#8a3f74", "#e0a3cc");
        if let (Some(t), Ok(c)) = (table.lookup("block"), gdk::RGBA::parse(if dark { "#17141c" } else { "#ffffff" })) { t.set_foreground_rgba(Some(&c)) }
        self.margin.queue_draw();
    }

    pub fn toast(&self, text: &str) { self.toasts.add_toast(adw::Toast::new(text)) }
    fn doc<T>(&self, f: impl FnOnce(&mut Project) -> T) -> Option<T> { self.open.borrow_mut().as_mut().map(|o| f(&mut o.project)) }
    fn cursor(&self) -> usize { let b = self.view.buffer(); b.iter_at_mark(&b.get_insert()).offset() as usize }

    /// With RAVN_MEASURE set, say how long it is from now until it is seen on screen: for
    /// scripts/measure.sh, which holds the app to what docs/product/jobs.md promises.
    fn measure(&self, what: &'static str) {
        if std::env::var_os("RAVN_MEASURE").is_none() { return }
        let Some(clock) = self.win.frame_clock() else { return };
        let (from, id) = (std::time::Instant::now(), Rc::new(RefCell::new(None)));
        *id.borrow_mut() = Some(clock.connect_after_paint({ let id = id.clone(); move |c| {
            eprintln!("{what} {:.1} ms", from.elapsed().as_secs_f64() * 1e3);
            if let Some(id) = id.take() { c.disconnect(id) }
        } }));
        self.view.queue_draw();
    }

    // ---- the text ----

    /// The user is about to type, or take out, something here.
    fn by_hand(&self, at: usize, removed: usize) { if let Some(o) = self.open.borrow().as_ref() { self.hands.borrow_mut().typed(&o.project.doc, at, removed) } }
    fn typed(&self, at: usize, removed: usize, text: &str) {
        self.measure("typed");
        let began = std::time::Instant::now();
        let c = self.doc(|p| p.doc.edit(at, removed, text));
        self.following.set(false);
        self.changed(c);
        self.show_follow();
        if std::env::var_os("RAVN_MEASURE").is_some() { eprintln!("worked {:.1} ms", began.elapsed().as_secs_f64() * 1e3) }
    }

    /// The document has changed: show it, and see that it is saved.
    fn changed(&self, change: Option<Change>) {
        let Some(c) = change else { return };
        self.put(&c);
        let b = self.view.buffer();
        b.place_cursor(&b.iter_at_offset(c.cursor as i32));
        self.view.scroll_mark_onscreen(&b.get_insert());
        self.keep_in_sight();
        self.said.set(None);
        self.touched();
        // What is marked moves with the text; what is new is looked for when the typing pauses.
        if self.find_bar.is_search_mode() {
            let nth = self.typed.get() + 1;
            self.typed.set(nth);
            let f = self.with(move |w, ()| if w.typed.get() == nth { w.show_matches(false) });
            glib::timeout_add_local_once(Duration::from_millis(200), move || f(()));
        }
    }

    fn undo(&self, how: fn(&mut Project) -> Option<Change>) {
        let c = self.doc(how).flatten();
        let at = c.as_ref().map(|c| self.hands.borrow().undone(c));
        self.changed(c);
        if let Some(at) = at { self.place_cursor(at) }
        self.timed();
    }

    // ---- editing with the keys ----

    pub fn in_text(&self) -> bool { self.view.is_focus() && self.open.borrow().is_some() }
    /// Start afresh when other keys are chosen.
    fn new_hands(&self) {
        if self.hands.borrow().keys() != commands::keys() { *self.hands.borrow_mut() = Hands::new(commands::keys()) }
        self.rest();
    }
    /// From where, and where the cursor is.
    fn selected(&self) -> (usize, usize) { let b = self.view.buffer(); (b.iter_at_mark(&b.selection_bound()).offset() as usize, self.cursor()) }
    fn place_cursor(&self, at: usize) { let b = self.view.buffer(); b.place_cursor(&b.iter_at_offset(at as i32)); self.view.scroll_mark_onscreen(&b.get_insert()); self.keep_in_sight() }

    /// A key in the text: whether it was a command of Vim's.
    pub fn press(&self, key: &Key, typed: Option<char>) -> bool {
        self.new_hands();
        let selected = self.selected();
        let does = self.open.borrow().as_ref().and_then(|o| self.hands.borrow_mut().press(&o.project.doc, key, typed, selected));
        let Some(does) = does else { return false };
        let runs = self.hands.borrow_mut().left();
        self.perform(does, runs);
        true
    }
    /// One of the commands that are only for the text.
    pub fn hand(&self, id: &str) {
        let selected = self.selected();
        let does = self.open.borrow().as_ref().map(|o| self.hands.borrow_mut().run(&o.project.doc, id, selected));
        self.perform(does.unwrap_or_default(), vec![]);
    }
    /// Do these.  What has changed after each of these numbers of steps, or from now on, is one step to undo.
    fn perform(&self, all: Vec<Do>, runs: Vec<usize>) {
        let now = self.doc(|p| p.doc.begin()).unwrap_or(0);
        let runs = if runs.is_empty() { vec![now] } else { runs };
        let b = self.view.buffer();
        for d in all {
            match d {
                Do::Select(a, z) => {
                    b.select_range(&b.iter_at_offset(z as i32), &b.iter_at_offset(a as i32));
                    self.view.scroll_mark_onscreen(&b.get_insert());
                    self.keep_in_sight();
                }
                Do::Edit(at, gone, new) => self.typed(at, gone, &new),
                Do::Copy(text) => { self.doc(|p| p.doc.copied()); self.copying.set(true); self.win.clipboard().set_text(&text); self.ours.set(true); self.copying.set(false) }
                Do::Paste(after, n) => self.paste(after, n, runs.clone()),
                Do::Run("undo") => self.undo(Project::undo),
                Do::Run("redo") => self.undo(Project::redo),
                Do::Run(id) => { let _ = WidgetExt::activate_action(&self.win, &format!("win.{id}"), None); }
                Do::Rows(n, on) => self.rows(n, on),
                Do::Halves(n, on) => {
                    let row = self.view.iter_location(&b.iter_at_mark(&b.get_insert())).height().max(1);
                    let rows = (self.view.visible_rect().height() - self.covered()) / row / 2;
                    self.rows(n * rows.max(1), on);
                }
                Do::Find(what, on) => { if !self.whole.is_active() { self.whole.set_active(true); self.only_this.set(true) } self.find_text.set_text(&what); self.go_match(on) }
                Do::Middle => { self.view.scroll_to_mark(&b.get_insert(), 0.0, true, 0.0, 0.5); }
            }
        }
        self.doc(|p| p.doc.one_step_since(&runs));
        self.rest();
    }
    /// So many rows down on the screen, or up.  On the first row and the last GTK goes to the end of it, and Vim stays.
    fn rows(&self, n: i32, on: bool) {
        let b = self.view.buffer();
        let row = || self.view.iter_location(&b.iter_at_mark(&b.get_insert())).y();
        let (was, at) = (row(), self.cursor());
        self.view.emit_by_name::<()>("move-cursor", &[&gtk::MovementStep::DisplayLines, &n, &on]);
        if self.hands.borrow().block() && row() == was {
            let at = b.iter_at_offset(at as i32);
            if on { b.move_mark(&b.get_insert(), &at) } else { b.place_cursor(&at) }
        }
    }
    /// What is on the clipboard, in the place of what is selected.
    fn paste_text(&self) {
        let f = self.with(|w, text: Option<String>| {
            let Some(text) = text.filter(|t| !t.is_empty() && w.view.is_editable()) else { return };
            let (a, b) = w.selected();
            let (from, to) = (a.min(b), a.max(b));
            w.by_hand(from, to - from);
            w.doc(|p| p.doc.begin());
            w.typed(from, to - from, &text);
            w.doc(|p| p.doc.begin());
            w.rest();
        });
        self.win.clipboard().read_text_async(gio::Cancellable::NONE, move |r| f(r.ok().flatten().map(Into::into)));
    }
    /// What writes a letter, also with an accent before it, is written at the cursor: in Emacs with the mark set the selection is let go of.
    pub fn let_go(&self) {
        let selected = self.selected();
        if selected.0 != selected.1 && self.hands.borrow_mut().region(selected) { self.place_cursor(selected.1) }
    }
    pub fn letters_are_commands(&self) -> bool { self.hands.borrow().block() }
    fn paste(&self, after: bool, n: usize, runs: Vec<usize>) {
        let f = self.with(move |w, text: Option<String>| {
            let selected = w.selected();
            let does = w.open.borrow().as_ref().map(|o| w.hands.borrow_mut().paste(&o.project.doc, text.as_deref(), after, n, selected));
            w.perform(does.unwrap_or_default(), runs.clone());
        });
        if self.ours.get() { return f(None) }
        self.win.clipboard().read_text_async(gio::Cancellable::NONE, move |r| f(r.ok().flatten().map(Into::into)));
    }
    /// The cursor is where these keys have it, and looks as they do.
    fn rest(&self) {
        let selected = self.selected();
        let at = self.open.borrow().as_ref().and_then(|o| self.hands.borrow_mut().rest(&o.project.doc, selected));
        if let Some(at) = at { let b = self.view.buffer(); b.place_cursor(&b.iter_at_offset(at as i32)) }
        self.show_block();
    }
    /// The letter the cursor is on, where letters are commands.  At the end of the text and in an empty turn the usual cursor is there.
    fn show_block(&self) {
        let (b, on) = (self.view.buffer(), self.hands.borrow().block());
        let at = b.iter_at_mark(&b.get_insert());
        let shown = on && !b.has_selection() && !at.ends_line();
        let mut end = at;
        if shown { end.forward_cursor_position(); }
        let now = (at.offset(), end.offset());
        if shown && self.blocked.get() == now { return }
        self.unblock();
        // Not hidden: without a cursor GTK's own keys scroll and do not move.
        if !shown { return self.view.remove_css_class("block") }
        self.blocked.set(now);
        self.view.add_css_class("block");
        b.apply_tag_by_name("block", &at, &end);
    }
    fn unblock(&self) {
        let (from, to) = self.blocked.take();
        if from < to { let b = self.view.buffer(); b.remove_tag_by_name("block", &b.iter_at_offset(from), &b.iter_at_offset(to)) }
    }
    /// What was found is gone to, in Vim, and not selected.
    fn no_selection_in_vim(&self) {
        if self.hands.borrow().block() { let (a, z) = self.selected(); if a != z { self.place_cursor(a.min(z)) } }
    }
    /// Emacs looks further with the key it looks with.
    pub fn finds_on(&self) -> bool {
        let on = self.find_bar.is_search_mode() && !self.find_text.text().is_empty() && !self.in_text();
        if on { self.go_match(true) }
        on
    }
    pub fn stop_finding(&self) -> bool { let on = self.find_bar.is_search_mode(); self.find_bar.set_search_mode(false); on }

    /// The cursor has come to rest: where it was before, if that is far off, can be gone back to.
    fn settle(&self) {
        let (was, now) = (self.stood.replace(self.cursor()), self.cursor());
        if let Some(o) = self.open.borrow().as_ref() { self.hands.borrow_mut().places.went(&o.project.doc, was, now) }
    }
    fn go_place(&self, on: bool) {
        self.settle();
        let now = self.cursor();
        let to = { let places = &mut self.hands.borrow_mut().places; if on { places.on(now) } else { places.back(now) } };
        let Some(to) = to else { return };
        self.stop_following();
        self.stood.set(to);
        self.select(to, 0);
        self.view.grab_focus();
    }

    fn put(&self, c: &Change) {
        self.hands.borrow_mut().changed(c);
        self.stood.set(c.cursor);
        self.put_in(c);
    }
    fn put_in(&self, c: &Change) {
        // Before the letters move from under it.
        self.unblock();
        self.applying.set(true);
        let b = self.view.buffer();
        if c.removed > 0 { b.delete(&mut b.iter_at_offset(c.at as i32), &mut b.iter_at_offset((c.at + c.removed) as i32)) }
        if !c.inserted.is_empty() { b.insert(&mut b.iter_at_offset(c.at as i32), &c.inserted) }
        self.applying.set(false);
        let (first, last) = match c.looks { Some(turns) => turns, None => self.doc(|p| (p.doc.place(c.at).0, p.doc.place(c.at + c.inserted.chars().count()).0)).unwrap_or_default() };
        self.mark(first, last, false);
    }

    fn touched(&self) {
        if let Some(o) = self.open.borrow_mut().as_mut() { o.saver.changed() }
        self.margin.queue_draw();
        self.show_subtitle(true);
        self.allow();
    }

    /// Style these turns, and underline the words the model was unsure of.  `fresh`: nothing is marked in them yet.
    fn mark(&self, first: usize, last: usize, fresh: bool) {
        let open = self.open.borrow();
        let Some(o) = open.as_ref() else { return };
        let b = self.view.buffer();
        let mut at = o.project.doc.offset(first);
        for turn in o.project.doc.turns.iter().take(last.saturating_add(1)).skip(first) {
            if !fresh {
                let (a, z) = (b.iter_at_offset(at as i32), b.iter_at_offset((at + turn.len()) as i32));
                for tag in Style::ALL.map(Style::id).iter().chain([&"doubt"]) { b.remove_tag_by_name(tag, &a, &z) }
            }
            for l in &turn.looks { b.apply_tag_by_name(l.style.id(), &b.iter_at_offset((at + l.at) as i32), &b.iter_at_offset((at + l.at + l.len) as i32)) }
            for w in turn.words.iter().filter(|w| (0.0..DOUBT).contains(&w.sure)) {
                b.apply_tag_by_name("doubt", &b.iter_at_offset((at + w.at) as i32), &b.iter_at_offset((at + w.at + w.len) as i32));
            }
            at += turn.len() + 1;
        }
    }

    /// Which buttons can be used.
    fn allow(&self) {
        let open = self.open.borrow();
        let p = open.as_ref().map(|o| &o.project);
        let on = |name: &str, yes: bool| if let Some(a) = self.win.lookup_action(name).and_downcast::<gio::SimpleAction>() { a.set_enabled(yes) };
        on("undo", p.is_some_and(|p| p.doc.can_undo()));
        on("redo", p.is_some_and(|p| p.doc.can_redo()));
        for name in ["export", "go-on", "quote", "earlier", "find", "replace", "find-next", "find-back", "place-back", "place-on", "play", "play-here", "back", "on", "slower", "faster", "doubt", "doubt-back", "checked", "unchecked", "timing", "said-now", "move-times", "another", "fit", "style", "larger", "smaller", "usual-size", "plain", "video"] { on(name, p.is_some()) }
        for name in ["subtitles", "subtitle-up", "subtitle-down", "subtitle-left", "subtitle-right"] { on(name, p.is_some_and(|p| !p.untimed) && self.frame.is_visible()) }
        for a in ravn_core::keys::ACTIONS.iter().filter(|a| Style::of(a.id).is_some() || ravn_core::keys::speaker(a.id).is_some()) { on(a.id, p.is_some()) }
        if let Some(p) = p {
            let doubts = find::doubtful(&p.doc, DOUBT).len();
            let mut say = Vec::new();
            if p.heard + 0.5 < p.duration && self.engine.borrow().is_some() { say.push(fill("Transcribing: {now} of {all}", &[("now", &clock(p.heard)), ("all", &clock(p.duration))])) }
            if p.checked > 0.0 && !p.untimed { say.push(fill("Checked to {time}", &[("time", &clock(p.checked))])) }
            self.doubt.set_label(&fill("{n} doubtful", &[("n", &doubts)]));
            self.doubts.set(doubts);
            self.show_doubt();
            self.title.set_subtitle(&say.join("  ·  "));
        }
    }
    fn show_doubt(&self) { self.doubt.set_visible(self.doubts.get() > 0 && !self.narrow.get()) }

    fn select(&self, at: usize, len: usize) {
        let b = self.view.buffer();
        // Going somewhere is not selecting with the mouse: what the middle button pastes stays what it
        // was, and the search field, which would lose it, keeps its own selection.
        let primary = self.view.primary_clipboard();
        b.remove_selection_clipboard(&primary);
        b.select_range(&b.iter_at_offset((at + len) as i32), &b.iter_at_offset(at as i32));
        b.add_selection_clipboard(&primary);
        self.view.scroll_to_mark(&b.get_insert(), 0.2, false, 0.0, 0.0);
    }

    fn go_turn(&self, on: bool) {
        let at = self.cursor();
        let to = self.doc(|p| { let (turn, into) = p.doc.place(at); p.doc.offset(if on { (turn + 1).min(p.doc.turns.len().saturating_sub(1)) } else if into > 0 { turn } else { turn.saturating_sub(1) }) });
        if let Some(to) = to { self.stop_following(); self.select(to, 0) }
    }

    fn go_doubt(&self, on: bool) {
        let at = self.cursor();
        let Some(all) = self.doc(|p| find::doubtful(&p.doc, DOUBT)) else { return };
        let to = if on { all.iter().find(|d| d.0 > at).or(all.first()) } else { all.iter().rev().find(|d| d.0 < at).or(all.last()) };
        match to {
            Some(&(a, n)) => { self.stop_following(); self.select(a, n); self.view.grab_focus(); self.no_selection_in_vim() }
            None => {
                let silent = self.doc(|p| p.doc.turns.iter().flat_map(|t| &t.words).any(|w| w.sure < 0.0)).unwrap_or(false);
                self.toast(&t(if silent { "The Norwegian model does not say which words it is unsure of." } else { "No doubtful words are left. The model can still be wrong where it was sure." }))
            }
        }
    }

    fn set_checked(&self, yes: bool) {
        let at = self.cursor();
        self.doc(|p| { let (turn, _) = p.doc.place(at); if let Some(t) = p.doc.turns.get(turn) { p.checked = if yes { t.ends() } else if turn == 0 { 0.0 } else { p.doc.turns[turn - 1].ends() } } });
        self.touched();
        if yes { self.go_turn(true) }
    }

    /// To the first turn that is not checked.
    fn go_unchecked(&self) {
        let to = self.doc(|p| p.doc.turns.iter().position(|t| t.ends() > p.checked + 0.01).map(|i| p.doc.offset(i))).flatten();
        match to { Some(at) => { self.stop_following(); self.select(at, 0); self.view.grab_focus(); } None => self.toast(&t("All of it is checked.")) }
    }

    // ---- who is speaking ----

    /// The turns the cursor or the selection is in.
    fn turns(&self) -> Option<std::ops::RangeInclusive<usize>> {
        let b = self.view.buffer();
        let (a, z) = b.selection_bounds().map_or_else(|| (self.cursor(), self.cursor()), |(a, z)| (a.offset() as usize, z.offset() as usize));
        self.doc(|p| p.doc.place(a).0..=p.doc.place(z).0)
    }
    /// Give them to one of the people, counted as the margin's list shows them.
    fn give_to(&self, speaker: usize) {
        let (Some(turns), at) = (self.turns(), self.cursor()) else { return };
        let c = self.doc(|p| { let who = *p.doc.people().get(speaker)?; Some(p.doc.set_speaker(turns, Some(who), at)) }).flatten();
        if c.is_none() { return self.toast(&fill("There is no speaker {n}. Click in the margin to add one.", &[("n", &(speaker + 1))])) }
        self.changed(c);
    }

    fn who(&self, x: f64, y: f64) {
        let (_, by) = self.view.window_to_buffer_coords(gtk::TextWindowType::Left, x as i32, y as i32);
        let (line, _) = self.view.line_at_y(by);
        let turn = line.line() as usize;
        let Some((names, now)) = self.doc(|p| {
            let people = p.doc.people();
            let now = p.doc.turns.get(turn).and_then(|t| t.speaker).and_then(|s| people.iter().position(|&i| i == s));
            (people.iter().map(|&i| p.doc.speakers[i].name.clone()).collect::<Vec<_>>(), now)
        }) else { return };
        self.view.buffer().place_cursor(&line);
        let list = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).margin_top(6).margin_bottom(6).margin_start(6).margin_end(6).build();
        let pop = gtk::Popover::builder().child(&list).build();
        pop.set_parent(&self.margin);
        pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        pop.connect_closed(|p| { let p = p.clone(); glib::idle_add_local_once(move || p.unparent()); });
        list.append(&gtk::Label::builder().label(t("Speaker")).css_classes(["heading"]).xalign(0.0).margin_start(8).margin_bottom(4).build());
        for (i, name) in names.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            row.append(&gtk::Image::builder().icon_name("object-select-symbolic").opacity(f64::from(now == Some(i))).build());
            row.append(&gtk::Label::builder().label(name).xalign(0.0).hexpand(true).build());
            if i < 9 { row.append(&gtk::Label::builder().label(commands::key_of(&format!("speaker-{}", i + 1))).css_classes(["caption", "quiet"]).build()) }
            let b = gtk::Button::builder().child(&row).css_classes(["flat"]).build();
            let (f, p) = (self.with(|w, i: usize| w.give_to(i)), pop.clone());
            b.connect_clicked(move |_| { p.popdown(); f(i) });
            list.append(&b);
        }
        let new = gtk::Entry::builder().placeholder_text(t("New speaker")).build();
        let (f, p) = (self.with(move |w, name: String| {
            let c = w.doc(|p| { let s = p.doc.speaker_named(&name); p.doc.set_speaker(turn..=turn, Some(s), p.doc.offset(turn)) });
            w.changed(c);
        }), pop.clone());
        new.connect_activate(move |e| if !e.text().trim().is_empty() { p.popdown(); f(e.text().into()) });
        list.append(&new);
        if let Some(who) = now {
            list.append(&gtk::Separator::builder().margin_top(6).margin_bottom(6).build());
            list.append(&gtk::Label::builder().label(t("Name")).css_classes(["heading"]).xalign(0.0).margin_start(8).build());
            let name = gtk::Entry::builder().text(&names[who]).build();
            let first = !voices::named(&names[who]);
            let (f, p) = (self.with(move |w, name: String| {
                let at = w.cursor();
                let c = w.doc(|p| p.doc.rename_speaker(p.doc.people()[who], &name, at));
                w.changed(c);
                if first && voices::named(name.trim()) { w.offer_to_learn(name.trim()) }
            }), pop.clone());
            name.connect_activate(move |e| { p.popdown(); f(e.text().into()) });
            list.append(&name);
            // Only for somebody with a name, and off until the user wants it: a voice points out a person.
            if !first {
                let knows = gtk::Switch::builder().active(Voices::load(&data()).knows(&names[who])).valign(gtk::Align::Center).build();
                let label = gtk::Label::builder().label(t("Remember this voice")).mnemonic_widget(&knows).xalign(0.0).hexpand(true).build();
                let row = gtk::Box::builder().spacing(16).margin_start(8).margin_end(8).margin_top(6).margin_bottom(2).tooltip_text(t("Ravn keeps numbers that say what the voice is like, on this computer only. Ask the person first.")).build();
                row.append(&label);
                row.append(&knows);
                let (f, p, name) = (self.with(|w, (name, on): (String, bool)| w.know(&name, on)), pop.clone(), names[who].clone());
                knows.connect_active_notify(move |s| { p.popdown(); f((name.clone(), s.is_active())) });
                list.append(&row);
            }
            // The name is what one comes here for, as long as it is only a number.
            if first { name.grab_focus(); pop.connect_show(move |_| { name.grab_focus(); }); }
        }
        pop.popup();
    }

    // ---- find and replace ----

    fn show_find(&self, replace: bool) {
        self.with_row.set_visible(replace);
        let b = self.view.buffer();
        if let Some((a, z)) = b.selection_bounds() { let s = b.text(&a, &z, false); if !s.contains('\n') && !s.is_empty() { self.find_text.set_text(&s) } }
        if self.only_this.take() { self.whole.set_active(false) }
        self.find_bar.set_search_mode(true);
        self.find_text.grab_focus();
        // The bar puts the cursor where it was once it is there: what is typed next is to replace what stands.
        let f = self.with(|w, ()| w.find_text.select_region(0, -1));
        glib::idle_add_local_once(move || f(()));
        self.show_matches(false);
    }
    fn matches(&self) -> Vec<(usize, usize)> {
        let mut what = vec![self.find_text.text().to_string()];
        what.extend(self.taken_along.borrow().iter().cloned());
        self.doc(|p| find::any(&p.doc, &what, self.whole.is_active())).unwrap_or_default()
    }
    /// What is looked for is another word now: offer the other ways the text spells it.
    fn sought(&self) {
        self.taken_along.borrow_mut().clear();
        while let Some(c) = self.also.first_child() { self.also.remove(&c) }
        let what = self.find_text.text();
        if let Some(time) = find::time(&what) {
            let span = self.doc(|p| p.doc.word_from(time).and_then(|(turn, w)| p.doc.span(turn, w))).flatten();
            if let Some((a, n)) = span {
                let b = self.view.buffer();
                b.remove_tag_by_name("match", &b.start_iter(), &b.end_iter());
                self.seek(time); self.stop_following(); self.select(a, n); return self.count.set_label(&clock(time)) }
        }
        let others = self.doc(|p| find::alike(&p.doc, &what)).unwrap_or_default();
        self.also.set_visible(!others.is_empty());
        if !others.is_empty() { self.also.append(&gtk::Label::builder().label(t("Also spelled")).css_classes(["quiet"]).build()) }
        for (word, n) in others {
            let b = gtk::ToggleButton::builder().label(format!("{word}  {n}")).tooltip_text(t("Find and replace this too")).build();
            let f = self.with(move |w, on: bool| { { let mut all = w.taken_along.borrow_mut(); all.retain(|a| *a != word); if on { all.push(word.clone()) } } w.show_matches(true) });
            b.connect_toggled(move |b| f(b.is_active()));
            self.also.append(&b);
        }
        self.show_matches(true);
    }
    /// Only those in sight are marked: there may be ten thousand.
    fn mark_matches(&self) {
        let b = self.view.buffer();
        b.remove_tag_by_name("match", &b.start_iter(), &b.end_iter());
        let all = self.found.borrow();
        if all.is_empty() { return }
        let seen = self.view.visible_rect();
        let at = |y: i32| self.view.line_at_y(y).0;
        let (from, mut to) = (at(seen.y() - seen.height()).offset() as usize, at(seen.y() + 2 * seen.height()));
        to.forward_to_line_end();
        let to = to.offset() as usize;
        self.marked.set((from, to));
        for &(a, n) in &all[all.partition_point(|m| m.0 < from)..] {
            if a > to { break }
            b.apply_tag_by_name("match", &b.iter_at_offset(a as i32), &b.iter_at_offset((a + n) as i32));
        }
    }
    fn show_matches(&self, go: bool) {
        let b = self.view.buffer();
        let all = if self.find_bar.is_search_mode() { self.matches() } else { Vec::new() };
        *self.found.borrow_mut() = all.clone();
        self.mark_matches();
        if !self.find_bar.is_search_mode() { return }
        let at = b.selection_bounds().map_or(self.cursor(), |s| s.0.offset() as usize);
        if go { if let Some(&(a, n)) = all.iter().find(|m| m.0 >= at).or(all.first()) { self.stop_following(); self.select(a, n) } }
        self.count_matches(&all);
    }
    fn count_matches(&self, all: &[(usize, usize)]) {
        let b = self.view.buffer();
        let at = b.selection_bounds().map_or(usize::MAX, |s| s.0.offset() as usize);
        if let Some(&(a, n)) = all.iter().find(|m| m.0 == at) {
            b.apply_tag_by_name("now", &b.iter_at_offset(a as i32), &b.iter_at_offset((a + n) as i32));
            self.view.add_css_class("at-match");
        }
        self.count.set_label(&match all.iter().position(|m| m.0 == at) {
            _ if self.find_text.text().is_empty() => String::new(),
            _ if all.is_empty() => t("None"),
            Some(i) => fill("{n} of {all}", &[("n", &(i + 1)), ("all", &all.len())]),
            None => all.len().to_string(),
        });
    }
    fn go_match(&self, on: bool) {
        let all = self.matches();
        // A time was written, and that is where one is.
        if all.is_empty() && find::time(&self.find_text.text()).is_some() { return }
        let at = self.view.buffer().selection_bounds().map_or(self.cursor(), |s| s.0.offset() as usize);
        let to = if on { all.iter().find(|m| m.0 > at).or(all.first()) } else { all.iter().rev().find(|m| m.0 < at).or(all.last()) };
        if let Some(&(a, n)) = to { self.stop_following(); self.select(a, n); if self.view.is_focus() { self.no_selection_in_vim() } }
        self.count_matches(&all);
    }
    fn replace(&self, everywhere: bool) {
        let (all, with) = (self.matches(), self.with.text());
        if all.is_empty() { return }
        if everywhere {
            let at = self.cursor();
            let c = self.doc(|p| p.doc.replace_all(&all, &with, at.min(all[0].0)));
            self.changed(c);
            self.sought();
            return self.toast(&fill("Replaced in {n} places. Ctrl+Z takes it back.", &[("n", &all.len())]));
        }
        let at = self.view.buffer().selection_bounds().map(|s| (s.0.offset() as usize, (s.1.offset() - s.0.offset()) as usize));
        if let Some((a, n)) = at.filter(|m| all.contains(m)) {
            let c = self.doc(|p| p.doc.replace_all(&[(a, n)], &with, a + with.chars().count()));
            self.changed(c);
        }
        self.go_match(true);
    }

    // ---- the sound ----

    fn toggle(&self) {
        let Some(p) = &self.player else { return self.toast(&t("GStreamer is missing on this computer, so Ravn cannot play sound.")) };
        if p.cannot() { return self.cannot_play() }
        if p.is_playing() {
            p.pause();
            // "Sync" must be now.
            let back = if self.timing.reveals_child() { 0.0 } else { Settings::load().step_back * p.speed() };
            if back > 0.0 { p.seek((p.time() - back).max(0.0)) }
        } else {
            self.following.set(true);
            p.play();
        }
        self.show_play();
    }
    fn play_from(&self, at: usize) {
        self.measure("played");
        let Some(time) = self.doc(|p| p.doc.time_at(at)) else { return };
        let Some(p) = &self.player else { return };
        p.seek(time);
        p.play();
        self.following.set(true);
        self.show_play();
    }
    /// The recording goes to where the sentence at the cursor begins, and plays on if it played.
    fn go_sentence(&self) {
        let picked = self.view.buffer().has_selection();
        if picked || self.timing.reveals_child() || !Settings::load().click_goes || !self.open.borrow().as_ref().is_some_and(|o| o.recording.is_file()) { return }
        let at = self.cursor();
        let Some(to) = self.doc(|p| (!p.untimed && !p.doc.turns.is_empty()).then(|| p.doc.sentence_at(at))).flatten() else { return };
        self.measure("went");
        self.seek(to);
        // The word is marked where it stands: the text must not move under the pointer.
        self.show_said(false);
        self.following.set(true);
        self.show_follow();
    }

    // ---- timing ----

    fn show_timing(&self, on: bool) {
        if on {
            if let Some(why) = self.doc(|p| p.not_timed()).flatten() { return self.toast(&t(why)) }
            self.find_bar.set_search_mode(false);
            self.timed();
        }
        self.show_card(on.then_some(&self.timing));
    }
    /// One card at a time.
    fn show_card(&self, card: Option<&gtk::Revealer>) {
        for c in [&self.timing, &self.style, &self.picked] { c.set_reveal_child(card == Some(c)) }
        if card.is_some() { self.toasts.add_css_class("over-card") } else { self.toasts.remove_css_class("over-card") }
        self.view.grab_focus();
        if card.is_some() { let f = self.with(|w, ()| w.keep_in_sight()); glib::timeout_add_local_once(Duration::from_millis(280), move || f(())); }
    }
    /// Something is selected, or no longer: the buttons that style it come and go.  Not while finding or timing, which select too.
    fn pick(&self) {
        self.settle();
        if !self.view.buffer().has_selection() { self.rest() }
        let on = self.view.buffer().has_selection() && self.view.is_focus() && !self.find_bar.is_search_mode() && !self.timing.reveals_child();
        if on == self.picked.reveals_child() { return }
        self.picked.set_reveal_child(on);
        if on { self.style.set_reveal_child(false); self.toasts.add_css_class("over-card") } else if !self.style.reveals_child() && !self.timing.reveals_child() { self.toasts.remove_css_class("over-card") }
    }
    /// The times are others: say so everywhere they are shown.
    fn timed(&self) {
        let pins = self.doc(|p| p.doc.pins.clone()).unwrap_or_default();
        self.tie.set_label(&match pins[..] {
            [] => String::new(),
            [a] => fill("Synced at {time}", &[("time", &clock(a))]),
            [a, b, ..] => fill("Synced at {a} and {b}", &[("a", &clock(a.min(b))), ("b", &clock(a.max(b)))]),
        });
        self.margin.queue_draw();
        self.said.set(None);
        self.show_said(false);
    }
    fn move_times(&self, by: f64) {
        let (at, picked) = (self.cursor(), self.view.buffer().has_selection().then(|| self.turns()).flatten());
        let some = picked.is_some();
        let went = self.doc(|p| p.shift(picked, by, at)).unwrap_or(0.0);
        if went == 0.0 { return if some { self.toast(&t("No more room between the turns")) } }
        self.touched();
        self.timed();
    }
    fn said_now(&self) {
        let (at, now) = (self.cursor(), self.player.as_ref().map_or(0.0, Player::time));
        if self.doc(|p| p.said_now(at, now)) != Some(true) { return self.toast(&t("That does not fit the other sync points")) }
        self.touched();
        self.timed();
    }

    fn seek(&self, to: f64) { if let Some(p) = &self.player { p.seek(to) } self.show_time() }
    /// Go to a moment of the sound, and show the text there.
    fn go(&self, to: f64) { self.seek(to); self.following.set(true); self.show_said(true) }
    fn skip(&self, by: f64) { if let Some(p) = &self.player { let to = p.time() + by; self.seek(to); self.show_said(false) } }
    fn faster(&self, by: f64) {
        let Some(p) = &self.player else { return };
        p.set_speed(((p.speed() + by) * 10.0).round() / 10.0);
        let s = p.speed();
        Settings::change(|c| c.speed = s);
        self.show_speed();
    }
    fn show_speed(&self) { let s = self.player.as_ref().map_or(1.0, Player::speed); self.speed.set_label(&format!("{s:.1}×")) }
    fn show_play(&self) {
        let on = self.player.as_ref().is_some_and(Player::is_playing);
        self.play.set_icon_name(if on { "media-playback-pause-symbolic" } else { "media-playback-start-symbolic" });
        self.play.set_tooltip_text(Some(&t(if on { "Stop (Tab)" } else { "Play (Tab)" })));
        self.show_time();
        self.show_said(false);
    }
    fn show_time(&self) {
        let now = self.player.as_ref().map_or(0.0, Player::time);
        self.moving.set(true);
        self.place.set_value(now);
        self.moving.set(false);
        self.time.set_label(&clock(now));
        self.sound.now.set(now);
        self.draw_waves();
    }
    fn stop_following(&self) { self.following.set(false); self.show_follow() }
    /// The way back to the sound is offered when the word being said is out of sight.
    fn show_follow(&self) {
        let away = || self.said.get().is_some_and(|(at, _)| {
            let (seen, word) = (self.view.visible_rect(), self.view.iter_location(&self.view.buffer().iter_at_offset(at as i32)));
            word.y() + word.height() < seen.y() || word.y() > seen.y() + seen.height()
        });
        self.follow_btn.set_reveal_child(!self.following.get() && self.player.as_ref().is_some_and(Player::is_playing) && away());
    }

    /// Mark the word that is being said, and keep it in sight while the view follows.
    /// What is being said, on the picture.  `anew`: also when it is the same one, for it may have been changed.
    fn show_subtitle(&self, anew: bool) {
        if self.dragged.get().is_some() { return }
        let on = self.frame.is_visible() && self.win.lookup_action("subtitles").and_then(|a| a.state()).and_then(|s| s.get::<bool>()).unwrap_or(true);
        let now = self.player.as_ref().map_or(0.0, Player::time) + ravn_core::doc::NEARLY;
        let (from, to) = self.until.get();
        if on && !anew && (from..to).contains(&now) { return }
        let cue = self.doc(|p| (on && !p.untimed).then(|| Some((p.doc.word_at_time(now)?.0, ravn_core::export::cue_at(&p.doc, now)?))).flatten()).flatten();
        self.shown.set(cue.as_ref().map(|c| c.0));
        self.until.set(cue.as_ref().map_or((0.0, 0.0), |(_, c)| (c.start, c.end)));
        self.subtitle.set_visible(cue.is_some());
        let Some((_, c)) = cue else { return };
        // As large as subtitles usually are for the picture: a twentieth of its height.
        let size = (self.film.height() as f64 / 18.0).max(9.0) * 0.75 * 1024.0;
        self.subtitle.set_markup(&format!("<span size=\"{}\">{}</span>", size as i32, c.markup()));
        self.stand(c.spot);
    }
    fn stand(&self, spot: u8) {
        let n = if spot == 0 { 1 } else { spot - 1 };
        let of = |n: u8| [gtk::Align::Start, gtk::Align::Center, gtk::Align::End][n as usize];
        self.subtitle.set_halign(of(n % 3));
        self.subtitle.set_valign(of(2 - n / 3));
        self.subtitle.set_justify([gtk::Justification::Left, gtk::Justification::Center, gtk::Justification::Right][(n % 3) as usize]);
        // A label that only moves is not drawn anew by itself.
        if let Some(p) = self.subtitle.parent() { p.queue_allocate(); p.queue_draw() }
    }
    /// The subtitles of this turn stand here; those of all that are selected when it is one of them.
    fn put_subtitle(&self, turn: usize, spot: u8) {
        let some = self.view.buffer().has_selection().then(|| self.turns()).flatten().filter(|t| t.contains(&turn)).unwrap_or(turn..=turn);
        let at = self.cursor();
        let c = self.doc(|p| p.doc.put(some, spot, at)).filter(|c| c.looks.is_some());
        if c.is_some() { self.touched() }
    }
    /// One step across or up, for the turn the cursor is in or those that are selected.
    fn move_subtitle(&self, across: i32, up: i32) {
        let Some(turn) = self.turns().map(|t| *t.start()) else { return };
        let Some(n) = self.doc(|p| p.doc.turns.get(turn).map(|t| if t.spot == 0 { 1 } else { i32::from(t.spot) - 1 })).flatten() else { return };
        self.put_subtitle(turn, (((n / 3 + up).clamp(0, 2)) * 3 + (n % 3 + across).clamp(0, 2) + 1) as u8);
    }

    fn show_said(&self, go: bool) {
        let now = self.player.as_ref().map_or(0.0, Player::time);
        self.show_subtitle(false);
        let (span, word) = self.doc(|p| p.doc.word_at_time(now + ravn_core::doc::NEARLY).filter(|_| !p.untimed).and_then(|(turn, w)| { let x = &p.doc.turns[turn].words[w]; Some((p.doc.span(turn, w)?, (x.start, x.end))) })).flatten().unzip();
        if self.sound.word.replace(word) != word { self.draw_waves() }
        if span == self.said.get() && !go { return self.show_follow() }
        let b = self.view.buffer();
        b.remove_tag_by_name("said", &b.start_iter(), &b.end_iter());
        self.said.set(span);
        self.show_follow();
        let Some((at, len)) = span else { return };
        let mut from = b.iter_at_offset(at as i32);
        b.apply_tag_by_name("said", &from, &b.iter_at_offset((at + len) as i32));
        if !self.following.get() { return }
        let (seen, word) = (self.view.visible_rect(), self.view.iter_location(&from));
        if go || word.y() < seen.y() + 10 || word.y() + word.height() > seen.y() + (seen.height() * 3 / 4).min(seen.height() - self.covered()) { self.view.scroll_to_iter(&mut from, 0.0, true, 0.0, 0.25); }
    }

    // ---- files ----

    fn show_recent(&self) {
        self.recent.remove_all();
        let all: Vec<PathBuf> = Settings::load().recent.into_iter().filter(|p| p.exists()).take(8).collect();
        self.recent.set_visible(!all.is_empty());
        for path in all {
            let folder = path.parent().map(|p| p.strip_prefix(glib::home_dir()).map_or(p.display().to_string(), |p| Path::new("~").join(p).display().to_string())).unwrap_or_default();
            let row = adw::ActionRow::builder().title(glib::markup_escape_text(&path.file_stem().unwrap_or_default().to_string_lossy())).subtitle(glib::markup_escape_text(&folder)).activatable(true).build();
            row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
            let f = self.with(move |w, ()| w.open(&path));
            row.connect_activated(move |_| f(()));
            self.recent.append(&row);
        }
    }

    /// Choose a file to open: anything, or only transcripts made elsewhere.
    fn choose(&self, import: bool) {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&t(if import { "Transcripts" } else { "Recordings and transcripts" })));
        for e in import::KINDS.iter().chain(if import { &[] } else { MEDIA }).chain(if import { &[][..] } else { &["ravn"] }) { filter.add_suffix(e) }
        let list = gio::ListStore::new::<gtk::FileFilter>();
        list.append(&filter);
        let f = self.with(|w, p: PathBuf| w.open(&p));
        gtk::FileDialog::builder().title(t(if import { "Import a transcript" } else { "Open a recording or a transcript" })).filters(&list).build()
            .open(Some(&self.win), gio::Cancellable::NONE, move |r| if let Some(p) = r.ok().and_then(|f| f.path()) { f(p) });
    }

    /// Open a transcript, or a recording: the one it has already, or else a new one.
    pub fn open(&self, path: &Path) {
        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
        if self.open.borrow().is_some() {
            // One transcript, one window.
            if let Some(app) = self.win.application().and_downcast::<adw::Application>() { let w = Win::new(&app); w.win.present(); w.open(&path) }
            return;
        }
        if import::is(&path) { return self.import(&path) }
        if import::is_other_text(&path) { return self.toast(&t("Ravn cannot read this kind of file. Save it as Word (.docx) or plain text, and import that.")) }
        let ours = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ravn"));
        let file = if ours { path.clone() } else { Project::beside(&path) };
        if file.exists() {
            match Project::load(&file) {
                Ok(p) => { let recording = p.recording(&file); self.show(Open { project: p, saver: Saver::new(file), recording }) }
                Err(Error::Newer) => self.toast(&t("This transcript was made with a newer Ravn. Update Ravn to open it.")),
                Err(Error::NotOurs) => self.toast(&t("This file is not a transcript Ravn can read. It is left as it is.")),
                Err(Error::Disk(why)) => self.toast(&fill("The file cannot be opened: {why}", &[("why", &why)])),
            }
            return;
        }
        if ours { return self.toast(&fill("The file cannot be opened: {why}", &[("why", &path.display())])) }
        self.ask_new(path, file);
    }

    /// A transcript from somewhere else, with the recording that lies beside them, if there is one.
    fn import(&self, path: &Path) {
        let Some((project, saver)) = import::beside(path) else { return self.toast(&t("Ravn found no transcript in this file.")) };
        let recording = project.recording(&saver.path);
        self.show(Open { project, saver, recording });
    }

    /// The transcript as it was at another time: opened beside this one, which stays as it is.
    fn earlier(&self) {
        let Some(file) = self.open.borrow().as_ref().map(|o| o.saver.path.clone()) else { return };
        let all = versions::all(&data().join("versions"), &file);
        if all.is_empty() { return self.toast(&t("There is no earlier version yet. Ravn keeps one for every hour you work.")) }
        let d = adw::Dialog::builder().title(t("Earlier versions")).content_width(440).build();
        let list = gtk::ListBox::builder().css_classes(["boxed-list"]).selection_mode(gtk::SelectionMode::None).margin_top(6).margin_bottom(22).margin_start(18).margin_end(18).build();
        for (when, kept) in all {
            let when = glib::DateTime::from_unix_local(when as i64).and_then(|d| d.format("%x  %H:%M")).unwrap_or_default();
            let row = adw::ActionRow::builder().title(when.as_str()).subtitle(t("Opens as a copy")).activatable(true).build();
            row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
            let (f, shut, file) = (self.with(|w, p: PathBuf| w.open(&p)), d.clone(), file.clone());
            row.connect_activated(move |_| {
                let to = saver::free(&file);
                shut.close();
                if std::fs::copy(&kept, &to).is_ok() { f(to) }
            });
            list.append(&row);
        }
        let bar = adw::ToolbarView::builder().content(&gtk::ScrolledWindow::builder().child(&list).propagate_natural_height(true).hscrollbar_policy(gtk::PolicyType::Never).build()).build();
        bar.add_top_bar(&adw::HeaderBar::new());
        d.set_child(Some(&bar));
        d.present(Some(&self.win));
    }

    fn quote(&self) {
        let Some((a, z)) = self.view.buffer().selection_bounds() else { return self.toast(&t("Select what you want to quote first.")) };
        let text = self.doc(|p| export::quote(p, a.offset() as usize, z.offset() as usize)).unwrap_or_default();
        self.win.clipboard().set_text(&text);
        self.toast(&t("Copied, with who said it and when."));
    }

    /// Listen to the recording to give each word of the text the time it was said.
    fn fit(&self) {
        let Some((recording, languages)) = self.open.borrow().as_ref().map(|o| (o.recording.clone(), o.project.languages.clone())) else { return };
        if !recording.is_file() { return self.toast(&t("Ravn needs the recording to find the times.")) }
        if self.engine.borrow().is_some() { return self.toast(&t("Ravn is still writing. It can find the times when it is done.")) }
        let go = self.with(|w, (languages, _): (Vec<String>, usize)| {
            w.doc(|p| p.languages = languages);
            *w.fitting.borrow_mut() = Some(Vec::new());
            w.listen();
        });
        if languages.is_empty() { self.ask(&recording, "Find the times", false, go) } else { go((languages, 0)) }
    }

    fn ask_new(&self, recording: PathBuf, file: PathBuf) {
        let media = recording.clone();
        self.ask(&media, "Transcribe", true, self.with(move |w, (languages, people)| {
            let mut project = Project::new(&recording, 0.0);
            project.dress = Settings::load().dress;
            (project.languages, project.people) = (languages, people);
            // Another window may have written it down while this one asked.
            if file.exists() { return w.open(&recording) }
            w.show(Open { project, saver: Saver::first(file.clone()), recording: recording.clone() });
            w.listen();
            // The dialog gives the keyboard back to what had it: the start page, which is gone.
            let f = w.with(|w, ()| { w.view.grab_focus(); });
            glib::timeout_add_local_once(Duration::from_millis(300), move || f(()));
        }));
    }
    /// What must be known before Ravn listens: the language, and for a new recording how many people there are.
    fn ask(&self, recording: &Path, button: &str, new: bool, go: impl Fn((Vec<String>, usize)) + 'static) {
        let name = recording.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let d = adw::AlertDialog::builder().heading(t("New transcript")).body(name).close_response("no").default_response("go").build();
        d.add_responses(&[("no", &t("Cancel")), ("go", &t(button))]);
        d.set_response_appearance("go", adw::ResponseAppearance::Suggested);
        let choices: [(&str, &[&str]); 4] = [("Norwegian", &["no"]), ("English", &["en"]), ("Norwegian and English", &["no", "en"]), ("Another European language", &[])];
        let before = Settings::load().languages;
        let language = adw::ComboRow::builder().title(t("Language")).model(&gtk::StringList::new(&choices.iter().map(|c| t(c.0)).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>())).build();
        let guess = if ravn_core::words::system().starts_with(['n']) { 0 } else { 1 };
        language.set_selected(if before.is_empty() { guess } else { choices.iter().position(|c| c.1 == before).unwrap_or(3) as u32 });
        let people = adw::ComboRow::builder().title(t("Speakers")).model(&gtk::StringList::new(&[t("Find out").as_str(), "1", "2", "3", "4", "5", "6"])).build();
        let list = gtk::ListBox::builder().css_classes(["boxed-list"]).selection_mode(gtk::SelectionMode::None).build();
        // Room for the choices to be read whole.
        list.set_width_request(360);
        list.append(&language);
        if new { list.append(&people) }
        d.set_extra_child(Some(&list));
        let f = move |()| {
            let languages: Vec<String> = choices[language.selected() as usize].1.iter().map(|s| s.to_string()).collect();
            Settings::change(|s| s.languages = languages.clone());
            go((languages, people.selected() as usize));
        };
        d.connect_response(Some("go"), move |_, _| f(()));
        // Enter goes on, wherever one is, except in an open list of choices.
        let keys = gtk::EventControllerKey::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
        let (dialog, go) = (d.downgrade(), Cell::new(true));
        keys.connect_key_pressed(move |_, key, _, _| {
            let Some(d) = dialog.upgrade() else { return glib::Propagation::Proceed };
            let choosing = d.root().and_then(|r| r.focus()).is_some_and(|f| f.ancestor(gtk::Popover::static_type()).is_some());
            if choosing || !matches!(key, gdk::Key::Return | gdk::Key::KP_Enter) || d.default_response().is_none() { return glib::Propagation::Proceed }
            if go.replace(false) { d.emit_by_name_with_details::<()>("response", glib::Quark::from_str("go"), &[&"go"]); d.set_close_response(""); d.force_close(); }
            glib::Propagation::Stop
        });
        d.add_controller(keys);
        d.present(Some(&self.win));
    }

    fn show(&self, open: Open) {
        self.measure("opened");
        let (path, recording, cursor, time, duration, text) = (open.saver.path.clone(), open.recording.clone(), open.project.cursor, open.project.time, open.project.duration, open.project.doc.text());
        self.title.set_title(&path.file_stem().unwrap_or_default().to_string_lossy());
        self.win.set_title(Some(&format!("{} – Ravn", self.title.title())));
        let mut open = open;
        open.saver.versions = Some(data().join("versions"));
        *self.open.borrow_mut() = Some(open);
        if path.exists() { Settings::opened(&path) }
        // Before the text is there: ten hours of it are slow to lay out twice.
        self.wear();
        self.applying.set(true);
        self.view.buffer().set_text(&text);
        self.applying.set(false);
        self.mark(0, usize::MAX, true);
        self.show_length(duration);
        self.stack.set_visible_child_name("edit");
        self.toasts.add_css_class("over-player");
        self.view.grab_focus();
        self.find_sound(&recording, time);
        let b = self.view.buffer();
        b.place_cursor(&b.iter_at_offset(cursor as i32));
        // Once the lines have been laid out, where the user was can be shown.
        let f = self.with(|w, ()| { let b = w.view.buffer(); w.view.scroll_to_mark(&b.get_insert(), 0.25, false, 0.0, 0.0); w.keep_in_sight() });
        glib::timeout_add_local_once(Duration::from_millis(80), move || f(()));
        self.allow();
        self.say_state();
    }
    fn show_length(&self, duration: f64) { self.moving.set(true); self.place.set_range(0.0, duration.max(0.1)); self.moving.set(false); self.length.set_label(&clock(duration)); self.sound.duration.set(duration) }

    fn find_sound(&self, recording: &Path, time: f64) {
        let Some(p) = &self.player else { return };
        if !recording.is_file() { return }
        self.play_file(recording, Settings::load().video);
        self.read_waves(recording);
        p.set_speed(Settings::load().speed);
        if time > 0.0 { p.seek(time) }
        self.show_speed();
        self.show_time();
    }
    fn play_file(&self, recording: &Path, picture: bool) {
        let Some(p) = &self.player else { return };
        self.frame.set_visible(false);
        self.film.set_paintable(gdk::Paintable::NONE);
        let file = recording.to_path_buf();
        let f = self.with(move |w, whole: bool| {
            if !whole && picture {
                // The sound may be all right where the picture is not.
                let (w, file, at) = (w.clone(), file.clone(), w.player.as_ref().map_or(0.0, Player::time));
                glib::idle_add_local_once(move || { w.play_file(&file, false); w.seek(at); w.show_play() });
                return
            }
            if let Some(p) = &w.player { p.pause() }
            w.show_play();
            if !whole { w.cannot_play() }
        });
        p.open(recording, picture, f);
    }
    /// Say that the recording cannot be played, and what the computer needs when that is why.  What has
    /// to be fetched stays until it is closed: a name to copy is not read in five seconds.
    fn cannot_play(&self) {
        if let Some(said) = self.unplayable.take() { said.dismiss() }
        let lacks = self.player.as_ref().map(Player::lacks).unwrap_or_default();
        let said = if lacks.is_empty() {
            adw::Toast::new(&t("This computer cannot play the recording. The text can still be corrected."))
        } else {
            let needs = fill("This computer needs {what} to play the recording. The text can still be corrected.", &[("what", &lacks.join(", "))]);
            adw::Toast::builder().title(needs).timeout(0).build()
        };
        self.toasts.add_toast(said.clone());
        self.unplayable.replace(Some(said));
    }
    /// A picture that is hidden is not worked on either.
    fn show_video(&self, on: bool) {
        Settings::change(|s| s.video = on);
        let Some(recording) = self.open.borrow().as_ref().map(|o| o.recording.clone()).filter(|r| r.is_file()) else { return };
        let Some(p) = &self.player else { return };
        let (at, playing) = (p.time(), p.is_playing());
        self.play_file(&recording, on);
        p.seek(at);
        if playing { p.play() }
        self.show_play();
    }

    fn draw_waves(&self) { if let Some(s) = self.strip.get() { s.queue_draw() } }
    /// Have the engine say how loud the recording is all the way through, while the user works on.
    fn read_waves(&self, recording: &Path) {
        self.stop_waves();
        *self.sound.waves.borrow_mut() = Default::default();
        let Ok(mut child) = engine().arg("--waves").arg(recording).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return };
        let (out, run) = (child.stdout.take().expect("asked for"), self.reading.get());
        *self.outline.borrow_mut() = Some(child);
        let (tell, told) = async_channel::bounded(64);
        std::thread::spawn(move || for line in BufReader::new(out).lines().map_while(Result::ok) { if let Ok(e) = serde_json::from_str::<Event>(&line) { if tell.send_blocking(e).is_err() { break } } });
        let w = self.me.clone();
        glib::spawn_future_local(async move {
            while let Ok(e) = told.recv().await {
                let Some(w) = w.upgrade().filter(|w| w.reading.get() == run) else { return };
                if let Event::Waves { at, letters } = e { w.sound.waves.borrow_mut().add(at, &letters); w.draw_waves() }
            }
            let Some(w) = w.upgrade().filter(|w| w.reading.get() == run) else { return };
            w.stop_waves();
            // A text from elsewhere does not say how long its recording is.
            let long = w.sound.waves.borrow().len() as f64 / ravn_core::waves::A_SECOND as f64;
            if long > w.sound.duration.get() { w.doc(|p| p.duration = long); w.show_length(long); w.show_time() }
        });
    }
    fn stop_waves(&self) { self.reading.set(self.reading.get() + 1); if let Some(mut c) = self.outline.take() { let _ = c.kill(); let _ = c.wait(); } }

    /// What is wrong or unfinished, and what can be done about it.
    fn say_state(&self) {
        let open = self.open.borrow();
        let Some(o) = open.as_ref() else { return };
        let (text, button) = if let Some(why) = &o.saver.failed { (fill("Not saved: {why}. Ravn keeps trying.", &[("why", why)]), None) }
            else if o.project.media.as_os_str().is_empty() { (t("This text has no recording yet."), Some(t("Choose one…"))) }
            else if !o.recording.is_file() { (t("The recording is not where it was. The text is here."), Some(t("Locate…"))) }
            else if o.project.untimed && self.engine.borrow().is_none() { (t("This text has no times yet. Ravn can find them in the recording."), Some(t("Auto-sync"))) }
            else if self.engine.borrow().is_none() && (o.project.duration == 0.0 || o.project.heard + 1.0 < o.project.duration) && !o.project.finished { (fill("Transcribed to {time}.", &[("time", &clock(o.project.heard))]), Some(t("Go on"))) }
            else { (String::new(), None) };
        self.banner.set_title(&text);
        self.banner.set_button_label(button.as_deref());
        self.banner.set_revealed(!text.is_empty());
    }
    fn finish_or_find(&self) {
        let (there, untimed) = self.open.borrow().as_ref().map_or((false, false), |o| (o.recording.is_file(), o.project.untimed));
        if there { return if untimed { self.fit() } else { self.listen() } }
        self.find_recording();
    }
    /// The recording is somewhere else, or it is another one of the same: the camera's, and not the recorder's.
    fn find_recording(&self) {
        if self.engine.borrow().is_some() { return self.toast(&t("Ravn is still writing. Choose another recording when it is done.")) }
        let f = self.with(|w, path: PathBuf| w.use_recording(&path));
        gtk::FileDialog::builder().title(t("Choose recording")).build().open(Some(&self.win), gio::Cancellable::NONE, move |r| if let Some(p) = r.ok().and_then(|f| f.path()) { f(p) });
    }

    fn use_recording(&self, path: &Path) {
        let before = self.open.borrow_mut().as_mut().map(|o| { let was = std::mem::replace(&mut o.recording, path.into()); o.project.media = path.into(); was });
        // Another one has a length of its own.  The outline tells it.
        let other = before.is_some_and(|b| b.is_file() && b != path);
        if other { self.doc(|p| p.duration = 0.0); self.show_length(0.0) }
        self.touched();
        self.find_sound(path, 0.0);
        self.say_state();
        if other && self.doc(|p| p.not_timed().is_none()) == Some(true) { self.show_timing(true) }
    }

    fn save(&self) {
        let (at, time) = (self.cursor(), self.player.as_ref().map_or(0.0, Player::time));
        let job = {
            let mut open = self.open.borrow_mut();
            let Some(o) = open.as_mut() else { return };
            (o.project.cursor, o.project.time) = (at, time);
            let began = std::time::Instant::now();
            let job = o.saver.begin(&o.project);
            if job.is_some() && std::env::var_os("RAVN_MEASURE").is_some() { eprintln!("copied {:.1} ms", began.elapsed().as_secs_f64() * 1e3) }
            job
        };
        let Some(job) = job else { return };
        let (tell, told) = async_channel::bounded(1);
        std::thread::spawn(move || { let _ = tell.send_blocking(job.run()); });
        let w = self.me.clone();
        glib::spawn_future_local(async move {
            let (Ok(done), Some(w)) = (told.recv().await, w.upgrade()) else { return };
            let (failed, moved) = w.open.borrow_mut().as_mut().map(|o| { let was = o.saver.failed.is_some(); let first = !Settings::load().recent.contains(&o.saver.path); let moved = o.saver.end(done); if first || moved { Settings::opened(&o.saver.path) } (was || o.saver.failed.is_some(), moved) }).unwrap_or_default();
            if moved { w.toast(&t("Another program has changed this file. Yours is saved beside it, under a name of its own.")) }
            if failed { w.say_state() }
            if w.closing.get() { w.win.close() }
        });
    }

    /// The window is asked to close: when everything is saved, it does.
    fn leave(&self) -> glib::Propagation {
        self.stop_engine();
        self.stop_waves();
        // Where the user was is worth keeping, even when nothing was typed.
        if !self.closing.replace(true) { if let Some(o) = self.open.borrow_mut().as_mut().filter(|o| o.saver.path.exists()) { o.saver.moved() } }
        let (unsaved, failed) = self.open.borrow().as_ref().map_or((false, None), |o| (o.saver.unsaved(), o.saver.failed.clone()));
        if !unsaved { return glib::Propagation::Proceed }
        if let Some(why) = failed {
            self.closing.set(false);
            let d = adw::AlertDialog::builder().heading(t("Your last changes are not saved")).body(fill("{why}. If you close now, they are lost.", &[("why", &why)])).close_response("stay").default_response("stay").build();
            d.add_responses(&[("stay", &t("Keep it open")), ("lose", &t("Close anyway"))]);
            d.set_response_appearance("lose", adw::ResponseAppearance::Destructive);
            let f = self.with(|w, ()| w.win.destroy());
            d.connect_response(Some("lose"), move |_, _| f(()));
            d.present(Some(&self.win));
        } else { self.save() }
        glib::Propagation::Stop
    }

    // ---- the engine ----

    /// What is heard while looking for times: nothing of it is put in the text.
    /// Somebody has just got a name: the moment to say that Ravn can know them again.
    fn offer_to_learn(&self, name: &str) {
        let there = self.open.borrow().as_ref().is_some_and(|o| o.recording.is_file() && !o.project.untimed);
        if !there || Voices::load(&data()).knows(name) { return }
        let toast = adw::Toast::builder().title(glib::markup_escape_text(&fill("Remember the voice of {name}?", &[("name", &name)]))).button_label(t("Remember")).timeout(8).build();
        let (f, name) = (self.with(|w, name: String| w.know(&name, true)), name.to_string());
        toast.connect_button_clicked(move |_| f(name.clone()));
        self.toasts.add_toast(toast);
    }

    /// Learn somebody's voice from what they say here, or forget it.
    fn know(&self, name: &str, on: bool) {
        if !on {
            let said = match Voices::change(&data(), |v| v.forget(name)) { Ok(_) => fill("The voice of {name} is forgotten.", &[("name", &name)]), Err(e) => saver::why(&e) };
            return self.toast(&said);
        }
        let Some((recording, untimed, said)) = self.open.borrow().as_ref().map(|o| {
            let d = &o.project.doc;
            (o.recording.clone(), o.project.untimed, d.people().into_iter().find(|&i| d.speakers[i].name == name).map(|i| d.said_by(i)).unwrap_or_default())
        }) else { return };
        if !recording.is_file() { return self.toast(&t("Ravn needs the recording to learn a voice.")) }
        if untimed { return self.toast(&t("Find the time of each word first. Then Ravn knows where to listen.")) }
        let mut c = engine();
        c.arg("--voice").arg(&recording).arg("--models").arg(models_dir()).args(["--at", &voices::places(&said)]);
        let (tell, told) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let out = c.stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| o.stdout).unwrap_or_default();
            let _ = tell.send_blocking(out.split(|b| *b == b'\n').filter_map(|l| serde_json::from_slice(l).ok()).find(|e| matches!(e, Event::Like { .. } | Event::Failed { .. })));
        });
        let (w, name) = (self.me.clone(), name.to_string());
        glib::spawn_future_local(async move {
            let Ok(e) = told.recv().await else { return };
            let said = match voices::learned(&data(), &name, e) { Ok((_, said)) | Err(said) => said };
            if let Some(w) = w.upgrade() { w.toast(&said) }
        });
    }

    fn heard_time(&self, e: Event) {
        match e {
            Event::Turn { turn, heard } => {
                if let Some(all) = self.fitting.borrow_mut().as_mut() { all.extend(turn.words.iter().map(|w| (turn.word(w).to_string(), w.start, w.end))) }
                let duration = self.doc(|p| p.duration).unwrap_or(0.0).max(1.0);
                self.progress.set_fraction(heard / duration);
                self.title.set_subtitle(&fill("Syncing: {now} of {all}", &[("now", &clock(heard)), ("all", &clock(duration))]));
            }
            Event::Done => {
                let all = self.fitting.take().unwrap_or_default();
                let fits = self.doc(|p| p.fit(&all)) == Some(true);
                if fits { self.touched(); self.timed(); self.show_said(true) }
                self.toast(&t(if fits { "Text and recording are in sync" } else { "Too little of the text is said in this recording. Is it the right one? Nothing was changed." }));
            }
            _ => {}
        }
    }

    fn stop_engine(&self) { self.run.set(self.run.get() + 1); if let Some(mut c) = self.engine.take() { let _ = c.kill(); let _ = c.wait(); } }

    /// Transcribe what is left of the recording; first, if need be, ask to download what that takes.
    fn listen(&self) {
        let Some((recording, from, languages, people)) = self.open.borrow().as_ref().map(|o| (o.recording.clone(), o.project.heard, o.project.languages.clone(), o.project.people)) else { return };
        let models = models_dir();
        let (from, people) = if self.fitting.borrow().is_some() { (0.0, 1) } else { (from, people) };
        let missing = models::missing(&models, &languages);
        let languages = languages.join(",");
        if missing.is_empty() {
            let mut c = engine();
            c.arg(&recording).arg("--models").arg(models).args(["--languages", &languages, "--from", &from.to_string(), "--speakers", &people.to_string()]);
            if self.fitting.borrow().is_none() && !Voices::load(&data()).is_empty() { c.arg("--know"); }
            if from > 0.0 { if let Some(s) = self.doc(|p| p.doc.so_far()) { c.args(["--so-far", &s]); } }
            return self.start(c, false);
        }
        let fetch = |how: &str| { let mut c = engine(); c.arg(how).arg("--models").arg(&models).args(["--languages", &languages]); c };
        // What is on the computer already is put in its place first, without a connection.
        if models::beside(&models).is_some() && !self.taken.replace(true) { return self.start(fetch("--take"), true) }
        let (get, size) = (fetch("--get"), missing.iter().map(|f| f.size).sum());
        let d = adw::AlertDialog::builder().heading(t("Ravn needs its speech models first"))
            .body(fill("It downloads {size} from GitHub and Hugging Face, once. After that it needs no connection. Your recording and your text are never sent anywhere.", &[("size", &words::amount(size, &words::language()))])).close_response("no").default_response("go").build();
        d.add_responses(&[("no", &t("Not now")), ("go", &t("Download"))]);
        d.set_response_appearance("go", adw::ResponseAppearance::Suggested);
        let get = RefCell::new(Some(get));
        let f = self.with(move |w, ()| if let Some(c) = get.take() { w.start(c, true) });
        d.connect_response(Some("go"), move |_, _| f(()));
        let f = self.with(|w, ()| { w.fitting.take(); });
        d.connect_response(Some("no"), move |_, _| f(()));
        d.present(Some(&self.win));
        self.say_state();
    }

    /// Run the engine and do what it says.  With `then`, listen when it is done: it was downloading.
    fn start(&self, mut command: Command, then: bool) {
        self.stop_engine();
        let Ok(mut child) = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return self.toast(&t("The part of Ravn that listens is missing. Install Ravn again.")) };
        let (out, run) = (child.stdout.take().expect("asked for"), self.run.get());
        *self.engine.borrow_mut() = Some(child);
        self.progress.set_visible(true);
        self.progress.set_fraction(0.0);
        self.say_state();
        let (tell, told) = async_channel::bounded(64);
        std::thread::spawn(move || for line in BufReader::new(out).lines().map_while(Result::ok) { if let Ok(e) = serde_json::from_str::<Event>(&line) { if tell.send_blocking(e).is_err() { break } } });
        let w = self.me.clone();
        glib::spawn_future_local(async move {
            let (mut done, mut told_why) = (false, false);
            while let Ok(e) = told.recv().await {
                let Some(w) = w.upgrade().filter(|w| w.run.get() == run) else { return };
                done |= e == Event::Done;
                told_why |= matches!(e, Event::Failed { .. });
                if !(then && e == Event::Done) { w.heard(e) }
            }
            let Some(w) = w.upgrade().filter(|w| w.run.get() == run) else { return };
            w.stop_engine();
            if !then { w.fitting.take(); }
            w.progress.set_visible(false);
            w.say_state();
            w.allow();
            if then && done { w.listen() }
            if !done && !told_why { w.toast(&t("The part of Ravn that listens stopped by itself. What it wrote is here, and it can go on.")) }
        });
    }

    fn heard(&self, e: Event) {
        if self.fitting.borrow().is_some() && matches!(e, Event::Turn { .. } | Event::Done | Event::Voices { .. }) { return self.heard_time(e) }
        match e {
            Event::Opened { duration } => { self.doc(|p| p.duration = duration); self.show_length(duration); self.title.set_subtitle(&t("Listening for who is speaking…")) }
            Event::Fetching { done, all } => {
                self.progress.set_fraction(done as f64 / all.max(1) as f64);
                let said = |n| words::amount(n, &words::language());
                self.title.set_subtitle(&fill("Downloading speech models: {done} of {all}", &[("done", &said(done)), ("all", &said(all))]));
            }
            Event::Waves { .. } => {}
            // Later parts of a long recording: how far it is written says more.
            Event::Voices { done } => if self.doc(|p| p.heard) == Some(0.0) { self.progress.set_fraction(done * 0.15) },
            Event::Like { voices } => {
                let names = self.doc(|p| p.doc.known(Voices::load(&data()).whose(&voices))).unwrap_or_default();
                if !names.is_empty() { self.toast(&fill("Known by voice: {names}", &[("names", &names.join(", "))])) }
            }
            Event::Turn { turn, heard } => {
                let b = self.view.buffer();
                // The insertion point and the other end of what is selected: neither may move with what is put after them.
                let ends = [b.get_insert(), b.selection_bound()].map(|m| b.iter_at_mark(&m).offset());
                let Some((c, duration)) = self.doc(|p| { p.heard = heard; (p.doc.hear(turn, |n| fill("Speaker {n}", &[("n", &n)])), p.duration) }) else { return };
                self.put_in(&c);
                b.select_range(&b.iter_at_offset(ends[0]), &b.iter_at_offset(ends[1]));
                self.progress.set_fraction(0.15 + 0.85 * heard / duration.max(1.0));
                self.touched();
            }
            Event::Done => { let some = self.doc(|p| { p.finished = true; p.heard = p.duration; !p.doc.turns.is_empty() }); self.touched(); self.toast(&t(if some == Some(true) { "Transcription finished" } else { "No speech was found in this recording." })) }
            Event::Failed { why } => self.toast(&t(match why {
                Why::Unreadable => "The recording cannot be read.",
                Why::UnknownFormat => "Ravn does not know this kind of file. Save it as MP3, M4A or WAV and try again.",
                Why::NoSound => "There is no sound in this file.",
                Why::Models => "A speech model is damaged or missing.",
                Why::Offline => "The speech models could not be downloaded. Is there a connection? What has come is kept.",
                Why::Full => "There is no room for the speech models on this disk. What has come is kept.",
            })),
        }
    }

    // ---- out ----

    fn export(&self) {
        let untimed = self.doc(|p| p.untimed).unwrap_or(false);
        let d = adw::Dialog::builder().title(t("Export")).content_width(460).build();
        let list = gtk::ListBox::builder().css_classes(["boxed-list"]).selection_mode(gtk::SelectionMode::None).build();
        for to in export::To::ALL {
            let (name, about) = to.says();
            let can = !(untimed && to.needs_times());
            let row = adw::ActionRow::builder().title(t(name)).subtitle(t(if can { about } else { "Needs the time of each word" })).activatable(true).sensitive(can).build();
            row.add_suffix(&gtk::Label::builder().label(format!(".{}", to.extension())).css_classes(["quiet"]).build());
            let (f, shut) = (self.with(move |w, ()| w.export_to(to)), d.clone());
            row.connect_activated(move |_| { shut.close(); f(()) });
            list.append(&row);
        }
        let page = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(14).margin_top(6).margin_bottom(22).margin_start(18).margin_end(18).build();
        page.append(&list);
        let bar = adw::ToolbarView::builder().content(&gtk::ScrolledWindow::builder().child(&page).propagate_natural_height(true).hscrollbar_policy(gtk::PolicyType::Never).build()).build();
        bar.add_top_bar(&adw::HeaderBar::new());
        d.set_child(Some(&bar));
        d.present(Some(&self.win));
    }
    fn export_to(&self, to: export::To) {
        let Some(path) = self.open.borrow().as_ref().map(|o| o.saver.path.clone()) else { return };
        let title = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let ask = gtk::FileDialog::builder().title(t("Export")).initial_name(format!("{title}.{}", to.extension())).build();
        if let Some(folder) = path.parent() { ask.set_initial_folder(Some(&gio::File::for_path(folder))) }
        let f = self.with(move |w, path: PathBuf| {
            let bytes = match w.doc(|p| export::export(p, to, &title)) { Some(Ok(b)) => b, Some(Err(why)) => return w.toast(&why), None => return };
            match ravn_core::write_atomic(&path, &bytes) {
                Ok(()) => {
                    let toast = adw::Toast::builder().title(fill("Saved {name}", &[("name", &path.file_name().unwrap_or_default().to_string_lossy())])).button_label(t("Show")).build();
                    let win = w.win.clone();
                    toast.connect_button_clicked(move |_| gtk::FileLauncher::new(Some(&gio::File::for_path(&path))).open_containing_folder(Some(&win), gio::Cancellable::NONE, |_| {}));
                    w.toasts.add_toast(toast);
                }
                Err(e) => w.toast(&fill("Not saved: {why}", &[("why", &ravn_core::saver::why(&e))])),
            }
        });
        ask.save(Some(&self.win), gio::Cancellable::NONE, move |r| if let Some(p) = r.ok().and_then(|f| f.path()) { f(p) });
    }

    fn settings(&self) {
        let now = Settings::load();
        let d = adw::PreferencesDialog::builder().title(t("Settings")).content_width(520).build();
        let page = adw::PreferencesPage::new();
        let playing = adw::PreferencesGroup::builder().title(t("Playing")).build();
        let back = adw::SpinRow::with_range(0.0, 10.0, 0.5);
        back.set_title(&t("Rewind on pause"));
        back.set_subtitle(&t("Seconds"));
        back.set_value(now.step_back);
        back.connect_value_notify(|r| { let v = r.value(); Settings::change(|s| s.step_back = v) });
        playing.add(&back);
        let goes = adw::SwitchRow::builder().title(t("Click text to jump in the recording")).active(now.click_goes).build();
        goes.connect_active_notify(|r| { let v = r.is_active(); Settings::change(|s| s.click_goes = v) });
        playing.add(&goes);
        let names: Vec<&str> = Keys::ALL.iter().map(|k| k.1).collect();
        let typing = adw::PreferencesGroup::new();
        let keys = adw::ComboRow::builder().title(t("Keyboard shortcuts")).model(&gtk::StringList::new(&names)).selected(Keys::ALL.iter().position(|k| k.0 == now.keys).unwrap_or(0) as u32).build();
        let f = self.with(|w, i: u32| if let Some(k) = Keys::ALL.get(i as usize) { commands::choose(k.0); w.new_hands() });
        keys.connect_selected_notify(move |r| f(r.selected()));
        typing.add(&keys);
        let look = adw::PreferencesGroup::builder().title(t("Colours")).build();
        let own = adw::SwitchRow::builder().title(t("Use system colours")).active(now.computer_colours).build();
        own.connect_active_notify(|r| { let v = r.is_active(); Settings::change(|s| s.computer_colours = v); crate::colours::wear() });
        look.add(&own);
        let files = adw::PreferencesGroup::builder().title(t("Files")).description(t("Transcripts are saved beside their recordings. When you delete one, delete its earlier versions here too.")).build();
        for (name, dir) in [("Earlier versions", data().join("versions")), ("Speech models", models_dir())] {
            let row = adw::ActionRow::builder().title(t(name)).subtitle(glib::markup_escape_text(&dir.display().to_string())).build();
            let b = gtk::Button::builder().icon_name("folder-open-symbolic").tooltip_text(t("Show in the file manager")).valign(gtk::Align::Center).css_classes(["flat"]).build();
            let win = self.win.clone();
            b.connect_clicked(move |_| { let _ = std::fs::create_dir_all(&dir); gtk::FileLauncher::new(Some(&gio::File::for_path(&dir))).launch(Some(&win), gio::Cancellable::NONE, |_| {}) });
            row.add_suffix(&b);
            files.add(&row);
        }
        let known = adw::PreferencesGroup::builder().title(t("Saved voices")).build();
        let names = Voices::load(&data()).names();
        known.set_description(Some(&t(if names.is_empty() { "Nobody. To know somebody again in later recordings, click their name in a transcript." } else { "They get their names by themselves in new recordings. What is kept is numbers, not sound, and only on this computer." })));
        for name in names {
            let row = adw::ActionRow::builder().title(glib::markup_escape_text(&name)).build();
            let b = gtk::Button::builder().label(t("Forget")).valign(gtk::Align::Center).css_classes(["flat"]).build();
            let (f, g, r) = (self.with(|w, name: String| w.know(&name, false)), known.clone(), row.clone());
            b.connect_clicked(move |_| { f(name.clone()); g.remove(&r) });
            row.add_suffix(&b);
            known.add(&row);
        }
        for g in [&playing, &typing, &known, &look, &files] { page.add(g) }
        d.add(&page);
        d.present(Some(&self.win));
    }
}
