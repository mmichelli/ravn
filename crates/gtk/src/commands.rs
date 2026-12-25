//! The keys, and the list of everything that can be done.  Which key does what is the core's
//! ([`ravn_core::keys`]); the window's actions carry the same names.
use crate::{settings::data, window::Win};
use adw::prelude::*;
use gtk::{gdk, gio, glib, pango};
use ravn_core::{hands::{self, Keys}, keys::{self, Action, Key, Keymap, Press}, words::{fill, t}};
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::SystemTime};

thread_local! {
    static KEYMAP: RefCell<Keymap> = RefCell::default();
    static KEYS: Cell<Keys> = const { Cell::new(Keys::Vscode) };
    static READ: Cell<Option<SystemTime>> = const { Cell::new(None) };
    /// Buttons whose tips say their action's key.
    static SHOWN: RefCell<Vec<(glib::WeakRef<gtk::Button>, &'static str, String)>> = const { RefCell::new(Vec::new()) };
}

fn file() -> PathBuf { data().join(keys::FILE) }
fn changed() -> Option<SystemTime> { std::fs::metadata(file()).and_then(|m| m.modified()).ok() }

/// The key of an action as it is shown; empty when it has none.
pub fn key_of(id: &str) -> String { KEYMAP.with_borrow(|m| m.shown(id)) }

/// Whose keys the text is edited with.
pub fn keys() -> Keys { KEYS.get() }
pub fn choose(keys: Keys) {
    crate::settings::Settings::change(|s| s.keys = keys);
    load();
}

fn tip(b: &gtk::Button, action: &str, tip: &str) {
    let key = key_of(action);
    b.set_tooltip_text(Some(&if key.is_empty() { tip.to_string() } else { format!("{tip} ({key})") }));
}
/// Have a button's tip say its key, also after the key is changed.
pub fn show_key(b: &gtk::Button, action: &'static str, says: String) {
    tip(b, action, &says);
    SHOWN.with_borrow_mut(|all| { all.retain(|s| s.0.upgrade().is_some()); all.push((b.downgrade(), action, says)) });
}

/// Read the user's keys.  What is wrong in the file, to be told.
fn load() -> Option<String> {
    READ.set(changed());
    KEYS.set(crate::settings::Settings::load().keys);
    let (map, wrong) = Keymap::load(&file(), false, KEYS.get());
    KEYMAP.set(map);
    SHOWN.with_borrow(|all| for (b, action, says) in all { if let Some(b) = b.upgrade() { tip(&b, action, says) } });
    wrong.into_iter().next()
}
/// Read them now, and again whenever the file is saved.
pub fn follow(app: &adw::Application) {
    let tell = |app: &adw::Application, wrong: Option<String>| if let Some(first) = wrong {
        if let Some(w) = app.active_window() { let _ = w.activate_action("win.tell", Some(&first.to_variant())); }
    };
    let (wrong, a) = (load(), app.downgrade());
    if wrong.is_some() { let a = a.clone(); glib::timeout_add_local_once(std::time::Duration::from_secs(1), move || if let Some(a) = a.upgrade() { tell(&a, wrong) }); }
    glib::timeout_add_seconds_local(2, move || {
        let Some(app) = a.upgrade() else { return glib::ControlFlow::Break };
        if changed() != READ.get() { tell(&app, load()) }
        glib::ControlFlow::Continue
    });
}

/// The key that was pressed, named as in the file: by what it types without Shift, and by what it typed.
fn pressed(key: gdk::Key, code: u32, group: i32, held: gdk::ModifierType) -> [Option<Key>; 2] {
    use gdk::ModifierType as M;
    let named = |k: gdk::Key, shift: bool| {
        let name = match k {
            gdk::Key::Return | gdk::Key::KP_Enter => "enter".into(),
            gdk::Key::ISO_Left_Tab => "tab".into(),
            gdk::Key::Page_Up => "pageup".into(),
            gdk::Key::Page_Down => "pagedown".into(),
            gdk::Key::space => "space".into(),
            other => match other.to_unicode().filter(|c| !c.is_control()) { Some(c) => c.to_lowercase().to_string(), None => other.name()?.to_lowercase() },
        };
        Some(Key { ctrl: held.contains(M::CONTROL_MASK), alt: held.contains(M::ALT_MASK), shift, cmd: held.contains(M::SUPER_MASK), name })
    };
    let types = |k: gdk::Key| k.to_unicode().is_some_and(|c| !c.is_control());
    let plain = gdk::Display::default().and_then(|d| d.translate_key(code, M::empty(), group)).map_or(key, |(k, ..)| k);
    let (plain, shift) = (if types(key) && types(plain) { plain } else { key }, held.contains(M::SHIFT_MASK));
    // "+" and "?" are on Shift on some keyboards and not on others.
    [named(plain, shift), named(key, false).filter(|_| shift && types(key) && !key.to_unicode().is_some_and(char::is_alphabetic))]
}

/// The letter a key writes.  An accent that waits for a letter is a sign to Vim.
fn writes(key: gdk::Key, held: gdk::ModifierType) -> Option<char> {
    if held.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK) { return None }
    match key { gdk::Key::dead_circumflex => Some('^'), gdk::Key::dead_tilde => Some('~'), gdk::Key::dead_grave => Some('`'), _ => key.to_unicode().filter(|c| !c.is_control()) }
}

/// Have the keys run their actions in a window.
pub fn listen(win: &Win) {
    let keys = gtk::EventControllerKey::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
    let me = win.weak();
    keys.connect_key_pressed(move |on, key, code, held| {
        let Some(w) = me.upgrade() else { return glib::Propagation::Proceed };
        if on.current_event().and_then(|e| e.downcast::<gdk::KeyEvent>().ok()).is_some_and(|e| e.is_modifier()) { return glib::Propagation::Proceed }
        let (named, in_text) = (pressed(key, code, on.group() as i32, held), w.in_text());
        if in_text && !KEYMAP.with_borrow(|m| m.waits() || named.iter().flatten().any(|k| m.theirs(k))) {
            // An accent, or the key that puts letters together: the letter comes after it.
            let begins = key == gdk::Key::Multi_key || key.name().is_some_and(|n| n.starts_with("dead_"));
            if w.letters_are_commands() { if begins && writes(key, held).is_none() { return glib::Propagation::Stop } }
            else if KEYS.get() == Keys::Emacs && (begins || key == gdk::Key::Return || writes(key, held).is_some()) { w.let_go(); return glib::Propagation::Proceed }
            // "[" is on another key on many keyboards.
            let sign = key.to_unicode().filter(|c| c.is_ascii_punctuation()).map(String::from);
            if let Some(k) = &named[0] { if w.press(&Key { name: sign.unwrap_or(k.name.clone()), ..k.clone() }, writes(key, held)) { return glib::Propagation::Stop } }
        }
        for k in named.into_iter().flatten() {
            match KEYMAP.with_borrow_mut(|m| m.press(&k)) {
                // These are for the text; a field has its own.
                Press::Run(id) if hands::COMMANDS.contains(&id) => {
                    if in_text { w.hand(id); return glib::Propagation::Stop }
                    if id == "cancel" && w.stop_finding() { return glib::Propagation::Stop }
                }
                Press::Run("find") if KEYS.get() == Keys::Emacs && w.finds_on() => return glib::Propagation::Stop,
                Press::Run(action) => { let _ = WidgetExt::activate_action(&w.win, &format!("win.{action}"), None); return glib::Propagation::Stop }
                Press::Wait | Press::Broken => return glib::Propagation::Stop,
                Press::Nothing => {}
            }
        }
        glib::Propagation::Proceed
    });
    win.win.add_controller(keys);
}

/// Open the file of keys in the text editor; the first time it gets an explanation and an example.
pub fn edit(w: &Win) {
    let path = file();
    if let Err(e) = keys::make_file(&path) { return w.toast(&fill("The file for your keys could not be made: {why}", &[("why", &e)])) }
    let f = w.with(|w, ()| w.toast(&fill("Your keys are in {path}", &[("path", &file().display())])));
    gtk::FileLauncher::new(Some(&gio::File::for_path(&path))).launch(Some(&w.win), gio::Cancellable::NONE, move |r| if r.is_err() { f(()) });
}

/// Everything that can be done now, found by typing.
pub fn palette(w: &Rc<Win>) {
    let entry = gtk::SearchEntry::builder().placeholder_text(t("Search commands")).hexpand(true).search_delay(0).margin_top(12).margin_start(12).margin_end(12).build();
    let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Browse).build();
    let scroll = gtk::ScrolledWindow::builder().child(&list).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).margin_bottom(8).build();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 6);
    body.append(&entry);
    body.append(&scroll);
    let dialog = adw::Dialog::builder().title(t("Commands")).content_width(520).content_height(420).child(&body).focus_widget(&entry).css_classes(["spot"]).build();
    let found: Rc<RefCell<Vec<&'static Action>>> = Rc::default();
    let look = {
        let (names, win, list, found) = (w.names(), w.win.clone(), list.clone(), found.clone());
        move |typed: &str| {
            let now = keys::find(typed, &|a| {
                if !win.lookup_action(a.id).is_some_and(|x| x.is_enabled()) { return None }
                match keys::speaker(a.id) { Some(n) => names.get(n).map(|name| fill("Change speaker to {name}", &[("name", name)])), None => Some(t(a.title)) }
            });
            list.remove_all();
            list.set_placeholder(Some(&gtk::Label::builder().label(t("No matches")).css_classes(["quiet"]).margin_top(24).build()));
            for (a, name) in &now {
                let row = gtk::Box::builder().spacing(12).margin_top(9).margin_bottom(9).margin_start(8).margin_end(8).build();
                row.append(&gtk::Label::builder().label(name).xalign(0.0).hexpand(true).ellipsize(pango::EllipsizeMode::End).build());
                row.append(&gtk::Label::builder().label(key_of(a.id)).css_classes(["quiet"]).build());
                list.append(&row);
            }
            list.select_row(list.row_at_index(0).as_ref());
            scroll_to_top(&list);
            *found.borrow_mut() = now.into_iter().map(|f| f.0).collect();
        }
    };
    look("");
    entry.connect_search_changed(move |e| look(&e.text()));
    let pick = {
        let (win, list, dialog) = (w.win.clone(), list.clone(), dialog.clone());
        move || {
            let Some(a) = list.selected_row().and_then(|r| found.borrow().get(r.index() as usize).copied()) else { return };
            dialog.close();
            // Once the list is gone, so that what is asked for has the window to itself.
            let win = win.clone();
            glib::idle_add_local_once(move || { let _ = WidgetExt::activate_action(&win, &format!("win.{}", a.id), None); });
        }
    };
    let p = pick.clone();
    entry.connect_activate(move |_| p());
    list.connect_row_activated(move |_, _| pick());
    let arrows = gtk::EventControllerKey::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
    let d = dialog.clone();
    arrows.connect_key_pressed(move |_, key, _, _| {
        let step = match key { gdk::Key::Down => 1, gdk::Key::Up => -1, gdk::Key::Escape => { d.close(); return glib::Propagation::Stop } _ => return glib::Propagation::Proceed };
        if let Some(row) = list.row_at_index((list.selected_row().map_or(0, |r| r.index()) + step).max(0)) {
            list.select_row(Some(&row));
            // Typing goes on in the field, so the list is moved along by hand.
            if let Some(place) = row.compute_bounds(&list) { scroll.vadjustment().clamp_page(place.y().into(), (place.y() + place.height()).into()) }
        }
        glib::Propagation::Stop
    });
    dialog.add_controller(arrows);
    dialog.present(Some(&w.win));
}
fn scroll_to_top(list: &gtk::ListBox) { if let Some(s) = list.ancestor(gtk::ScrolledWindow::static_type()).and_downcast::<gtk::ScrolledWindow>() { s.vadjustment().set_value(0.0) } }

/// All the keys there are, and the ones that cannot be changed.
pub fn list(w: &Win) {
    let d = adw::Dialog::builder().title(t("Keyboard shortcuts")).content_width(460).build();
    let list = gtk::ListBox::builder().css_classes(["boxed-list"]).selection_mode(gtk::SelectionMode::None).build();
    let add = |what: &str, key: &str| {
        let row = adw::ActionRow::builder().title(glib::markup_escape_text(what)).build();
        row.add_suffix(&gtk::Label::builder().label(key).css_classes(["quiet"]).build());
        list.append(&row);
    };
    // Tab is the text's own key for it.
    add(&t("Play and stop"), &[t("Tab"), key_of("play")].iter().filter(|k| !k.is_empty()).cloned().collect::<Vec<_>>().join(", "));
    for (what, key) in [("Go to a sentence", "Click"), ("Play from a word", "Ctrl+click"), ("Previous or next turn", "Ctrl+↑ ↓"), ("Split a turn, or join two", "Enter, Backspace")] { add(&t(what), &t(key)) }
    for a in keys::ACTIONS.iter().filter(|a| a.id != "play") { let key = key_of(a.id); if !key.is_empty() { add(&t(a.title), &key) } }
    let change = gtk::Button::builder().label(t("Edit shortcuts")).css_classes(["pill"]).halign(gtk::Align::Center).build();
    let (f, shut) = (w.with(|w, ()| edit(w)), d.clone());
    change.connect_clicked(move |_| { shut.close(); f(()) });
    let page = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(16).margin_top(6).margin_bottom(22).margin_start(18).margin_end(18).build();
    page.append(&list);
    page.append(&change);
    let bar = adw::ToolbarView::builder().content(&gtk::ScrolledWindow::builder().child(&page).propagate_natural_height(true).hscrollbar_policy(gtk::PolicyType::Never).build()).build();
    bar.add_top_bar(&adw::HeaderBar::new());
    d.set_child(Some(&bar));
    d.present(Some(&w.win));
}
