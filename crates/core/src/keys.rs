//! Everything the app can be asked to do, by name, and the keys that ask for it.
//!
//! One list of actions ([`ACTIONS`]) is behind the command palette, the
//! buttons' key hints and the keymap file, in all three apps.  The keymap
//! file is written as in VS Code: later lines win, and a command with `-`
//! before it lets go of a key.
//!
//! ```json
//! [ { "key": "ctrl+k ctrl+t", "command": "timing" },
//!   { "key": "ctrl+t", "command": "-timing" } ]
//! ```

use crate::{hands::{Keys, COMMANDS}, words::{fill, t}};
use std::{fmt, path::Path};

/// The user's keymap file, beside the app's other settings.
pub const FILE: &str = "keymap.json";

/// One thing the app can do.  `keys` are its own keys; `mod` is Ctrl, or Cmd on a Mac.  `open`: it is done to a transcript, so there must be one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action { pub id: &'static str, pub title: &'static str, pub keys: &'static [&'static str], pub open: bool }

const fn text(id: &'static str, title: &'static str, keys: &'static [&'static str]) -> Action { Action { id, title, keys, open: true } }
const fn app(id: &'static str, title: &'static str, keys: &'static [&'static str]) -> Action { Action { id, title, keys, open: false } }

pub const ACTIONS: &[Action] = &[
    app("palette", "Show all commands", &["mod+shift+p"]),
    app("open", "Open a recording or a transcript", &["mod+o"]),
    app("import", "Import a transcript…", &[]),
    text("export", "Export", &["mod+e"]),
    // Tab plays too, in the text: that key is the text's own and cannot be changed.
    text("play", "Play and stop", &["mod+space"]),
    text("play-here", "Play from the cursor", &["mod+j"]),
    text("back", "Back 5 seconds", &["alt+left"]),
    text("on", "Forward 5 seconds", &["alt+right"]),
    text("slower", "Slower", &["alt+-"]),
    text("faster", "Faster", &["alt++", "alt+="]),
    text("undo", "Undo", &["mod+z"]),
    text("redo", "Redo", &["mod+shift+z", "mod+y"]),
    text("find", "Find", &["mod+f"]),
    text("replace", "Find and replace", &["mod+h"]),
    text("find-next", "Next match", &["f3"]),
    text("find-back", "Previous match", &["shift+f3"]),
    text("doubt", "Next doubtful word", &["f8"]),
    text("doubt-back", "Previous doubtful word", &["shift+f8"]),
    text("checked", "Checked to here", &["mod+enter"]),
    text("unchecked", "Uncheck from here", &["mod+shift+enter"]),
    text("go-on", "First unchecked turn", &["f7"]),
    text("place-back", "Go back", &["ctrl+alt+-"]),
    text("place-on", "Go forward", &["ctrl+shift+-"]),
    text("quote", "Copy as a quote", &["mod+shift+c"]),
    text("bold", "Bold", &["mod+b"]),
    text("italic", "Italic", &["mod+i"]),
    text("underline", "Underline", &["mod+u"]),
    text("mark-yellow", "Highlight yellow", &["mod+shift+h"]),
    text("mark-green", "Highlight green", &[]),
    text("mark-blue", "Highlight blue", &[]),
    text("plain", "Clear formatting", &["mod+\\"]),
    text("style", "Text style", &[]),
    text("larger", "Larger text", &["mod++", "mod+="]),
    text("smaller", "Smaller text", &["mod+-"]),
    text("usual-size", "Reset text size", &["mod+0"]),
    text("timing", "Timing", &["mod+t"]),
    text("fit", "Find the time of each word", &[]),
    text("another", "Change recording…", &[]),
    text("video", "Show or hide the video", &["f9"]),
    text("subtitles", "Show or hide subtitles", &["shift+f9"]),
    text("subtitle-up", "Move subtitle up", &["alt+shift+up"]),
    text("subtitle-down", "Move subtitle down", &["alt+shift+down"]),
    text("subtitle-left", "Move subtitle left", &["alt+shift+left"]),
    text("subtitle-right", "Move subtitle right", &["alt+shift+right"]),
    text("earlier", "Earlier versions", &[]),
    text("speaker-1", "Change to speaker 1", &["mod+1"]),
    text("speaker-2", "Change to speaker 2", &["mod+2"]),
    text("speaker-3", "Change to speaker 3", &["mod+3"]),
    text("speaker-4", "Change to speaker 4", &["mod+4"]),
    text("speaker-5", "Change to speaker 5", &["mod+5"]),
    text("speaker-6", "Change to speaker 6", &["mod+6"]),
    text("speaker-7", "Change to speaker 7", &["mod+7"]),
    text("speaker-8", "Change to speaker 8", &["mod+8"]),
    text("speaker-9", "Change to speaker 9", &["mod+9"]),
    app("settings", "Settings", &["mod+,"]),
    app("keys", "Keyboard shortcuts", &["f1", "mod+?"]),
    app("keymap", "Edit shortcuts", &[]),
    app("keys-vscode", "VS Code keys", &[]),
    app("keys-vim", "Vim keys", &[]),
    app("keys-emacs", "Emacs keys", &[]),
    app("about", "About Ravn", &[]),
    app("close", "Close the window", &["mod+w"]),
];

/// Where a Mac has another use for the key: Cmd+Space and Cmd+H are the system's, and Option with the arrows moves by word in every text.
const ON_A_MAC: &[(&str, &[&str])] = &[
    ("play", &["alt+cmd+p"]),
    ("back", &["alt+cmd+left"]),
    ("on", &["alt+cmd+right"]),
    ("replace", &["alt+cmd+f"]),
    ("subtitle-up", &["alt+shift+cmd+up"]),
    ("subtitle-down", &["alt+shift+cmd+down"]),
    ("subtitle-left", &["alt+shift+cmd+left"]),
    ("subtitle-right", &["alt+shift+cmd+right"]),
];

/// What each set of keys has besides, or in place of, the app's own; the one listed last is the one shown.  Off the Mac, where Ctrl is
/// also the app's: there Vim's and Emacs' own come first, and the commands they push away get another key.
const VSCODE: &[(&str, &str)] = &[("mod+l", "select-turn"), ("mod+shift+k", "delete-turn")];
const VIM: &[(&str, &str)] = &[("ctrl+shift+o", "open"), ("ctrl+shift+b", "bold"), ("ctrl+shift+i", "italic"), ("ctrl+shift+u", "underline"), ("ctrl+r", "redo")];
/// These keys Vim takes itself; here they are only to be shown.
const VIM_TELLS: &[(&str, &str)] = &[("/", "find"), ("u", "undo"), ("n", "find-next"), ("shift+n", "find-back"), ("ctrl+o", "place-back"), ("ctrl+i", "place-on"), (":", "palette")];
const EMACS: &[(&str, &str)] = &[
    ("ctrl+b", "letter-back"), ("ctrl+f", "letter-on"), ("alt+b", "word-back"), ("alt+f", "word-on"), ("ctrl+p", "row-up"), ("ctrl+n", "row-down"),
    ("ctrl+a", "turn-start"), ("ctrl+e", "turn-end"), ("alt+a", "sentence-back"), ("alt+e", "sentence-on"), ("alt+<", "text-start"), ("alt+>", "text-end"),
    ("ctrl+v", "page-down"), ("alt+v", "page-up"), ("ctrl+l", "middle"), ("ctrl+d", "delete-on"), ("alt+d", "delete-word-on"), ("alt+backspace", "delete-word-back"),
    ("ctrl+backspace", "delete-word-back"), ("ctrl+k", "delete-rest"), ("ctrl+shift+backspace", "delete-turn"), ("ctrl+space", "mark"), ("ctrl+x ctrl+x", "swap-mark"), ("ctrl+x h", "select-all"),
    ("ctrl+g", "cancel"), ("ctrl+w", "cut"), ("alt+w", "copy"), ("ctrl+y", "paste"), ("alt+y", "paste-older"), ("alt+c", "capital"), ("alt+u", "upper"), ("alt+l", "lower"),
    ("ctrl+t", "swap-letters"), ("ctrl+u", "nothing"), ("ctrl+x ctrl+s", "nothing"),
    ("ctrl+x ctrl+f", "open"), ("ctrl+x k", "close"), ("ctrl+x ctrl+c", "close"), ("ctrl+x u", "undo"), ("ctrl+/", "undo"), ("alt+_", "redo"), ("ctrl+r", "find-back"), ("ctrl+s", "find"),
    ("alt+%", "replace"), ("alt+x", "palette"), ("ctrl+x ctrl+space", "place-back"),
    ("ctrl+c ctrl+e", "export"), ("ctrl+c ctrl+t", "timing"), ("ctrl+c ctrl+b", "bold"), ("ctrl+c ctrl+i", "italic"), ("ctrl+c ctrl+u", "underline"),
];

/// Which set of keys an action chooses.
pub fn chosen(id: &str) -> Option<Keys> { match id { "keys-vscode" => Some(Keys::Vscode), "keys-vim" => Some(Keys::Vim), "keys-emacs" => Some(Keys::Emacs), _ => None } }

impl Action {
    fn own_keys(&self, mac: bool) -> &'static [&'static str] {
        ON_A_MAC.iter().find(|(id, _)| mac && *id == self.id).map_or(self.keys, |(_, keys)| keys)
    }
}

/// The speaker, from 0, an action gives the text to.
pub fn speaker(id: &str) -> Option<usize> { id.strip_prefix("speaker-")?.parse::<usize>().ok()?.checked_sub(1) }

/// What the keymap file holds when it is first opened.
pub const EXAMPLE: &str = "// Your own keys for Ravn.  Later lines win; a \"-\" before a command lets go of its key.\n[\n  // { \"key\": \"ctrl+k ctrl+t\", \"command\": \"timing\" },\n  // { \"key\": \"ctrl+m\", \"command\": \"mark-yellow\" }\n]\n";

/// Make the keymap file with its explanation, unless there is one.
pub fn make_file(path: &Path) -> std::io::Result<()> {
    if path.exists() { return Ok(()) }
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)? }
    let all: String = ACTIONS.iter().map(|a| format!("//   {:<14} {}\n", a.id, t(a.title))).chain(COMMANDS.iter().map(|id| format!("//   {id}\n"))).collect();
    std::fs::write(path, [EXAMPLE, "\n// The commands:\n", &all].concat())
}

/// A key with what is held down with it.  `name` is the letter or sign, or a
/// word such as `enter`, `space`, `escape`, `f9`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Key { pub ctrl: bool, pub alt: bool, pub shift: bool, pub cmd: bool, pub name: String }

const NAMES: &[&str] = &["enter", "space", "tab", "escape", "backspace", "delete", "up", "down", "left", "right", "home", "end", "pageup", "pagedown",
    "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12"];

/// Shift, off the Mac.  Windows' own font draws the arrow as a speck, so there it is spelled out.
const SHIFT: &str = if cfg!(windows) { "Shift" } else { "\u{21e7}" };

impl Key {
    /// `ctrl+shift+p`, in any order.  None when there is no such key.
    pub fn parse(text: &str, mac: bool) -> Option<Key> {
        let text = text.trim().to_lowercase();
        // The sign "+" is a key too: "ctrl++".
        let (held, name) = match text.strip_suffix("++") { Some(held) => (held, "+"), None => text.rsplit_once('+').unwrap_or(("", &text)) };
        let mut key = Key::default();
        for h in held.split('+').filter(|h| !h.is_empty()) {
            match h.trim() {
                "ctrl" | "control" => key.ctrl = true,
                "alt" | "option" => key.alt = true,
                "shift" => key.shift = true,
                "cmd" | "meta" | "super" | "win" => key.cmd = true,
                "mod" if mac => key.cmd = true,
                "mod" => key.ctrl = true,
                _ => return None,
            }
        }
        let name = match name.trim() { "esc" => "escape", "return" => "enter", "del" => "delete", other => other };
        if name.chars().count() != 1 && !NAMES.contains(&name) { return None }
        key.name = name.into();
        Some(key)
    }

    /// Whether the key types or moves something when an action does not take it.
    fn types(&self) -> bool {
        let function_key = self.name.len() > 1 && self.name.starts_with('f');
        !self.ctrl && !self.alt && !self.cmd && !function_key
    }

    /// As the buttons show it: `Ctrl ⇧ P`, `Ctrl Shift P` on Windows, or `⇧⌘P` on a Mac.
    fn shown(&self, mac: bool) -> String {
        let mut name = self.name.clone();
        if let Some(first) = name.get_mut(0..1) { first.make_ascii_uppercase() }
        for (word, sign) in [("Left", "←"), ("Right", "→"), ("Up", "↑"), ("Down", "↓"), ("-", "−")] { if name == word { name = sign.into() } }
        // A Mac's keyboard calls it Return.
        if mac && name == "Enter" { name = "Return".into() }
        // The one key with a word on it that every language has its own for.
        if name == "Space" { name = t("Space") }
        let signs = if mac {
            [(self.ctrl, "\u{2303}"), (self.alt, "\u{2325}"), (self.shift, "\u{21e7}"), (self.cmd, "\u{2318}")]
        } else {
            [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.cmd, "Super"), (self.shift, SHIFT)]
        };
        let mut parts: Vec<&str> = signs.iter().filter(|(held, _)| *held).map(|(_, sign)| *sign).collect();
        parts.push(&name);
        parts.join(if mac { "" } else { " " })
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (on, name) in [(self.ctrl, "ctrl+"), (self.alt, "alt+"), (self.shift, "shift+"), (self.cmd, "cmd+")] { if on { f.write_str(name)? } }
        f.write_str(&self.name)
    }
}

/// What a key press comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Run(&'static str),
    /// The first of two keys: the next one decides.
    Wait,
    /// The second key belonged to nothing.  It is used up.
    Broken,
    /// No action's key: it goes where it would have gone.
    Nothing,
}

/// One or two keys, and the action they run.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Binding { keys: Vec<Key>, id: &'static str,
    /// It is in the user's own file.
    theirs: bool,
    /// It is only shown: Vim takes the key.
    told: bool }

impl Binding {
    fn own(key: &str, id: &'static str, mac: bool, told: bool) -> Option<Binding> { Some(Binding { keys: vec![Key::parse(key, mac)?], id, theirs: false, told }) }
}

#[derive(Debug, Clone, Default)]
pub struct Keymap { bindings: Vec<Binding>, mac: bool, first: Option<Key> }

#[derive(serde::Deserialize)]
struct Line { key: String, command: String }

impl Keymap {
    /// The app's own keys, changed by the user's file.  Also what was wrong in the file, to be shown.
    pub fn read(text: &str, mac: bool, keys: Keys) -> (Keymap, Vec<String>) {
        // The one shown is the last: an action's first key is the one to tell about.
        let own = ACTIONS.iter().flat_map(|a| a.own_keys(mac).iter().rev().filter_map(move |k| Binding::own(k, a.id, mac, false)));
        let mut map = Keymap { bindings: own.collect(), mac, first: None };
        let more = match keys { Keys::Vscode => VSCODE, Keys::Vim if mac => &[], Keys::Vim => VIM, Keys::Emacs => EMACS };
        for (key, command) in more { let _ = map.add(&Line { key: (*key).into(), command: (*command).into() }, false); }
        // Cmd is what a Mac shows.
        if mac { map.bindings.sort_by_key(|b| b.keys.iter().any(|k| k.cmd)) }
        if keys == Keys::Vim { map.bindings.extend(VIM_TELLS.iter().filter_map(|(k, id)| Binding::own(k, known(id)?, mac, true))) }
        let mut wrong = vec![];
        let plain = without_comments(text);
        if plain.trim().is_empty() { return (map, wrong) }
        let lines: Vec<Line> = match serde_json::from_str(&plain) { Ok(l) => l, Err(e) => return (map, vec![fill("The file with your shortcuts has a mistake in it, so Ravn's own are used. ({e})", &[("e", &e)])]) };
        for line in lines {
            if let Err(why) = map.add(&line, true) { wrong.push(fill("A line in your file of keys was skipped ({first}). The rest is used.", &[("first", &why)])) }
        }
        (map, wrong)
    }

    pub fn load(file: &Path, mac: bool, keys: Keys) -> (Keymap, Vec<String>) { Keymap::read(&std::fs::read_to_string(file).unwrap_or_default(), mac, keys) }

    fn add(&mut self, line: &Line, theirs: bool) -> Result<(), String> {
        let keys: Vec<Key> = line.key.split_whitespace().map(|k| Key::parse(k, self.mac).ok_or_else(|| fill("There is no key \"{k}\"", &[("k", &k)]))).collect::<Result<_, _>>()?;
        let (gone, id) = match line.command.strip_prefix('-') { Some(id) => (true, id), None => (false, line.command.as_str()) };
        let Some(id) = known(id) else { return Err(fill("There is no command \"{id}\"", &[("id", &id)])) };
        if gone { self.bindings.retain(|b| b.keys != keys || b.id != id); return Ok(()) }
        let Some(first) = keys.first().filter(|_| keys.len() <= 2) else { return Err(fill("\"{key}\" has to be one key, or two in a row", &[("key", &line.key)])) };
        if first.types() { return Err(fill("\"{first}\" alone is for typing: hold Ctrl, Alt, or Cmd with it", &[("first", first)])) }
        // A key has one meaning: a first key of two is not also a key of its own.
        self.bindings.retain(|b| !b.keys.starts_with(&keys) && !keys.starts_with(&b.keys));
        self.bindings.push(Binding { keys, id, theirs, told: false });
        Ok(())
    }

    /// Whether the first of two keys was pressed, so that the next one is the keymap's.
    pub fn waits(&self) -> bool { self.first.is_some() }
    /// Whether the user has given this key a meaning in their file, which goes before Vim's.
    pub fn theirs(&self, key: &Key) -> bool { self.bindings.iter().any(|b| b.theirs && b.keys[0] == *key) }

    pub fn press(&mut self, key: &Key) -> Press {
        if let Some(first) = self.first.take() {
            let second = self.bindings.iter().find(|b| matches!(b.keys.as_slice(), [one, two] if *one == first && two == key));
            return second.map_or(Press::Broken, |b| Press::Run(b.id));
        }
        let Some(binding) = self.bindings.iter().find(|b| !b.told && b.keys[0] == *key) else { return Press::Nothing };
        if binding.keys.len() == 1 { return Press::Run(binding.id) }
        self.first = Some(key.clone());
        Press::Wait
    }

    /// The keys for an action as its button shows them; the user's own come first.  Empty without any.
    pub fn shown(&self, id: &str) -> String {
        self.bindings.iter().rev().find(|b| b.id == id).map(|b| b.keys.iter().map(|k| k.shown(self.mac)).collect::<Vec<_>>().join(" ")).unwrap_or_default()
    }

    /// Every key and its action, for an app that looks them up itself.
    pub fn all(&self) -> impl Iterator<Item = (String, &'static str)> + '_ {
        self.bindings.iter().filter(|b| !b.told).map(|b| (b.keys.iter().map(Key::to_string).collect::<Vec<_>>().join(" "), b.id))
    }
}

/// A command's name, as it is kept here.
fn known(id: &str) -> Option<&'static str> { ACTIONS.iter().map(|a| a.id).chain(COMMANDS.iter().copied()).find(|known| *known == id) }

/// JSON as people write it in VS Code: comments, and a comma after the last line.
fn without_comments(text: &str) -> String {
    let (mut out, mut rest, mut quoted) = (String::with_capacity(text.len()), text, false);
    while let Some(c) = rest.chars().next() {
        if !quoted && rest.starts_with("//") { rest = &rest[rest.find('\n').unwrap_or(rest.len())..]; continue }
        if !quoted && rest.starts_with("/*") { rest = rest.find("*/").map_or("", |end| &rest[end + 2..]); continue }
        let taken = if quoted && c == '\\' { rest.chars().take(2).map(char::len_utf8).sum() } else { c.len_utf8() };
        if c == '"' { quoted = !quoted }
        if !quoted && matches!(c, ']' | '}') {
            let end = out.trim_end().len();
            if out[..end].ends_with(',') { out.truncate(end - 1) }
        }
        out.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }
    out
}

/// How well what was typed fits a title, or None: whole words before starts
/// of words, and those before letters that only come in the right order.
fn fit(typed: &str, title: &str) -> Option<u32> {
    let title = title.to_lowercase();
    if title.contains(typed) { return Some(if title.starts_with(typed) { 0 } else { 1 }) }
    if typed.split_whitespace().all(|t| title.split_whitespace().any(|w| w.starts_with(t))) { return Some(2) }
    let first: String = title.split_whitespace().filter_map(|w| w.chars().next()).collect();
    first.contains(typed).then_some(3)
}

/// The actions to list for what was typed, best first.  `named` gives an action's name in the user's language, or None when it
/// cannot be done now.  The English name is known too: it is what other people call it; and so is its id, as the keys file names it.
pub fn find(typed: &str, named: &dyn Fn(&Action) -> Option<String>) -> Vec<(&'static Action, String)> {
    let typed = typed.trim().to_lowercase();
    let mut found: Vec<(u32, &Action, String)> = ACTIONS.iter().filter(|a| a.id != "palette").filter_map(|a| {
        let name = named(a)?;
        let how = [name.as_str(), a.title, &a.id.replace('-', " ")].iter().filter_map(|n| fit(&typed, n)).min()?;
        Some((how, a, name))
    }).collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|(_, a, name)| (a, name)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(s: &str) -> Key { Key::parse(s, false).unwrap() }
    fn map(json: &str) -> Keymap { Keymap::read(json, false, Keys::Vscode).0 }

    #[test]
    fn every_action_has_a_name_of_its_own_and_no_two_have_the_same_key() {
        for mac in [false, true] {
            let (mut ids, mut keys) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
            for a in ACTIONS {
                assert!(ids.insert(a.id), "{}", a.id);
                for k in a.own_keys(mac) { assert!(keys.insert(Key::parse(k, mac).unwrap_or_else(|| panic!("{k}")).to_string()), "{k}"); }
            }
            assert!(ON_A_MAC.iter().all(|(id, _)| ids.contains(id)));
        }
    }

    #[test]
    fn each_set_of_keys_is_whole_and_the_users_own_are_on_top() {
        for set in [VSCODE, VIM, VIM_TELLS, EMACS] { for (keys, id) in set { assert!(known(id).is_some() && keys.split(' ').all(|k| Key::parse(k, false).is_some()), "{keys} {id}") } }
        let mut m = Keymap::read("[{\"key\":\"ctrl+f\",\"command\":\"doubt\"}]", false, Keys::Emacs).0;
        assert_eq!([m.press(&key("ctrl+f")), m.press(&key("ctrl+k")), m.press(&key("ctrl+x")), m.press(&key("ctrl+f"))], [Press::Run("doubt"), Press::Run("delete-rest"), Press::Wait, Press::Run("open")]);
        assert_eq!((m.theirs(&key("ctrl+f")), m.theirs(&key("ctrl+k")), m.shown("undo"), m.shown("find")), (true, false, "Ctrl /".into(), "Ctrl S".into()));
        let mut m = Keymap::read("", false, Keys::Vim).0;
        assert_eq!((m.shown("find"), m.press(&key("/")), m.press(&key("ctrl+shift+b"))), ("/".into(), Press::Nothing, Press::Run("bold")));
        // Every command that had a key of its own still has one.
        for keys in [Keys::Vim, Keys::Emacs] { let m = Keymap::read("", false, keys).0; for a in ACTIONS.iter().filter(|a| !a.keys.is_empty() && a.id != "play") { assert!(!m.shown(a.id).is_empty(), "{keys:?} {}", a.id) } }
    }

    #[test]
    fn on_a_mac_the_systems_own_keys_are_left_alone() {
        let mut m = Keymap::read("", true, Keys::Vscode).0;
        for taken in ["cmd+space", "cmd+h", "alt+left", "alt+right", "alt+shift+left", "alt+shift+right"] { assert_eq!(m.press(&key(taken)), Press::Nothing, "{taken}"); }
        assert_eq!((m.press(&key("alt+cmd+left")), m.press(&key("alt+cmd+p"))), (Press::Run("back"), Press::Run("play")));
    }

    #[test]
    fn a_key_runs_its_action_and_the_users_file_changes_it() {
        assert_eq!(map("").press(&key("ctrl+t")), Press::Run("timing"));
        let mut m = map("// mine\n[ { \"key\": \"ctrl+k ctrl+t\", \"command\": \"timing\" }, { \"key\": \"ctrl+t\", \"command\": \"-timing\" }, ]");
        assert_eq!([m.press(&key("ctrl+t")), m.press(&key("ctrl+k")), m.press(&key("ctrl+t")), m.press(&key("ctrl+k")), m.press(&key("ctrl+z"))], [Press::Nothing, Press::Wait, Press::Run("timing"), Press::Wait, Press::Broken]);
        assert_eq!((m.shown("timing"), m.shown("import")), ("Ctrl K Ctrl T".into(), String::new()));
        // A key given to another is no longer the first one's.
        let mut m = map("[{ \"key\": \"ctrl+b\", \"command\": \"checked\" }]");
        assert_eq!((m.press(&key("ctrl+b")), m.shown("bold")), (Press::Run("checked"), String::new()));
    }

    #[test]
    fn the_key_that_is_told_about_is_the_first() {
        assert_eq!([map("").shown("redo"), map("").shown("faster"), map("").shown("keys")], ["Ctrl \u{21e7} Z", "Alt +", "F1"].map(|s| if cfg!(windows) { s.replace('\u{21e7}', "Shift") } else { s.to_string() }));
        assert_eq!(Keymap::read("", true, Keys::Emacs).0.shown("palette"), "\u{21e7}\u{2318}P");
    }

    #[test]
    fn a_wrong_line_is_told_about_and_the_rest_is_used() {
        let (mut m, wrong) = Keymap::read("[{\"key\":\"ctrl+m\",\"command\":\"dance\"},{\"key\":\"b\",\"command\":\"bold\"},{\"key\":\"ctrl+m\",\"command\":\"bold\"}]", false, Keys::Vscode);
        assert_eq!((wrong.len(), m.press(&key("ctrl+m")), m.press(&key("b"))), (2, Press::Run("bold"), Press::Nothing));
        let (mut m, wrong) = Keymap::read("[{", false, Keys::Vscode);
        assert_eq!((wrong.len(), m.press(&key("ctrl+t"))), (1, Press::Run("timing")));
        let dir = tempfile::tempdir().unwrap();
        make_file(&dir.path().join(FILE)).unwrap();
        let (made, wrong) = Keymap::load(&dir.path().join(FILE), false, Keys::Vscode);
        assert_eq!((made.shown("timing"), wrong), ("Ctrl T".into(), vec![]));
        assert!(std::fs::read_to_string(dir.path().join(FILE)).unwrap().contains("mark-yellow"));
    }

    #[test]
    fn an_action_is_found_by_any_part_of_its_name_in_both_languages() {
        let nb = |a: &Action| match a.id { "timing" => Some("Tider".into()), "speaker-1" => Some("Dette er Kari".into()), id if speaker(id).is_some() => None, _ => Some(a.title.to_string()) };
        let first = |typed: &str| find(typed, &nb).first().map(|f| f.0.id);
        assert_eq!([first("tid"), first("timing"), first("kari"), first("mark y"), first("zebra")], [Some("timing"), Some("timing"), Some("speaker-1"), Some("mark-yellow"), None]);
        assert!(!find("", &nb).iter().any(|f| f.0.id == "speaker-2" || f.0.id == "palette"));
    }
}
