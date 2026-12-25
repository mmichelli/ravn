//! The core as a helper process, for the Mac and Windows apps.
//!
//! The app starts one for each window and talks to it over standard input and output, a line of
//! JSON each way.  Nothing listens on a network port.  Places and lengths in the text are counted
//! in UTF-16 units, as NSTextView and RichEditBox count them.
//!
//! A request has an "id" and a "cmd"; its answer has the same id, and "ok".  What is said without
//! being asked has an "event" and no id.  Either may carry any of these, always in this order of use:
//!
//!   "change": {"at","removed","text","cursor"}   do this to the text on screen; "cursor" is null when it stays
//!   "rows":   {"from","removed","rows":[ROW…]}    the margin: a row for each line of the text
//!   "state":  STATE                               the rest of the window, whole
//!   "toast":  "…"                                 to show for a moment
//!
//!   ROW   {"name","who","time","start","checked","doubts":[[at,len]…],"looks":[[at,len,"bold"|"italic"|"underline"|"yellow"|"green"|"blue"]…],"spot"}   "name" is "" when the line above is
//!         by the same; "time" is "" as long as it is not known; "who" is the speaker's number from 0, or null; "doubts" are places in the line
//!   STATE {"title","path","recording"|null,"duration","speakers":["…"|null],"known":[true|false|null],"note","progress"|null,
//!          "banner"|null: {"text","button"|null,"does": what to ask when it is pressed: "listen", "fit", or "recording" with a path to find first},"undo","redo","doubtful","unsaved","pins":[seconds…],"dress":{"font":"plain"|"serif"|"typewriter","size":17,"apart":145},"not_timed": why the times cannot be moved | null}
//!         "speakers" is by number; null is somebody who turned out to be another: show none, and count past them.
//!         "known" is by the same numbers: true for those whose voice is known, null for one who has no name yet, only "Speaker 2"
//!
//! What can be asked:
//!   hello    data_dir, engine?, models?, system? (the computer's language, "nb-NO")
//!              → words {english: shown}, language, settings, recent [{"path","name","folder"}], exports [{"to","name","about","extension","needs_times"}] (one that needs times is offered grey, with "Needs the time of each word", while the banner says "fit"), media ["mp3"…], imports ["docx"…], folders {"models","versions"}, languages [{"name","codes"}]
//!   open     path (a recording, a transcript, or one to import: see "imports" from hello) → either "ask": {"name","languages"} for a new recording, to be answered with "begin",
//!              or "opened": {"text","cursor","time","speed"} and rows and state; "error": "…" when it cannot be
//!   begin    path, languages [codes], people (0: find out)     → "opened", and it listens
//!   edit     at, removed, text                                → change…   (do it when the answer comes, or at once and then only check it)
//!   undo, redo                                                → change…
//!   speaker  from, to (places in the text), who               → give these turns to a speaker there is
//!   somebody from, to, text                                   → give them to somebody by name, new or not
//!   rename   who, text                                        → a name everywhere; one that is taken makes the two one
//!   find     text, whole, also? ["…"]                         → "places": [[at,len]…]; "also": [["Isachsen",2]…], other ways the text
//!              spells it, to offer and send back as "also"; "time": 69.0 when a time was written (1:09): go there, to "places"[0]
//!   replace  text, whole, with, also?, only? (a place)        → change…, "count"
//!   doubt    at, back?                                        → "place": [at,len] | null, and a toast when there is none
//!   check    at, on                                           → checked up to and with the turn at a place, or not from it
//!   said     time                                             → "place": [at,len] | null: the word being said; "times": [start,end] | null: when
//!   time     at, sentence?                                    → "time": when the word there is said, or with sentence when its sentence begins: where a
//!              click goes (unless something was selected, the timing bar is open, or "click_goes" is off); null while there are no times
//!   style    from, to, text ("bold"… as in "looks"; "": none)    → the same style again takes it away; from and to the same: the word there.  Looks come in the rows
//!   subtitle time    → "subtitle": {"lines" (with <b>, <i>, <u>, &lt; &gt; &amp;), "spot", "until"}|null: what is on the picture then
//!   put      from, to, spot    → where the subtitles of these turns stand on the picture, as numbers on a keypad: 7 above to the left, 0 or 2 the usual place
//!   dress    dress: {"font","size","apart"}                    → how the whole text is set; "size" in pixels, "apart" in hundredths of it (125, 145, 175)
//!   actions  text, mac?, all? (also what needs an open transcript, when none is), names? {id: "…"|null}                → "actions": [{"id","name","key"}…] for what was typed, best first; names: what an action
//!              is called now ("speaker-1": "Give this to Kari"), or null when it cannot be done now (give null for the speakers there are not)
//!   keymap   mac?, on? (make the file if there is none)       → "keys": [["ctrl+k ctrl+t","timing"]…], "shown": {id: "Ctrl T"}, "path" of the file to
//!              open for changing them.  Ask again when the file changes.  "sets": [["vim","Vim"]…] to choose from, "chosen", and "block" (see "press")
//!   shift    time (seconds, less than 0 for earlier), from?, to?  → moves the times of all, or of the turns from … to; a toast when they have no room
//!   tie      at, time                                         → the word at a place is said at this moment.  "pins" in the state are the moments tied so far
//!   place    at, time                                         → keeps where the user is
//!   know     who, on                                          → learn a speaker's voice from what they say here, to be named by itself in later
//!              recordings, or forget it.  Learning takes a moment: a toast and a new state say how it went.  Ask only for people with a name
//!   voices   forget? (a name)                                 → "voices": ["Kari"…], the people whose voices are known
//!   quote    from, to                                         → "text"
//!   waves                                                     → the sound as waves, for as long as it takes, as events:
//!              "event": "waves", "from": a letter's number, "heights": "0O7…", "done": true | false.  There are 50 letters to a second, from
//!              '0' (nothing) to 'O' (full height): (letter - '0') / 31.  What comes takes the place of what was there from "from" on
//!   fit      languages? [codes]                               → listen to the recording to give each word of the text its time; or
//!              "ask": {"name","languages"} when the language is not known: ask, without the number of people, and send "fit" again
//!   export   to, path                                         → writes it
//!   listen                                                    → go on transcribing; "download": {"size"} when models must be asked for first
//!   download                                                  → the user said yes: fetch them, then listen
//!   stop                                                      → stop transcribing
//!   recording path                                            → this is where the recording is
//!   versions                                                  → "versions": [{"when" (seconds since 1970),"path"}]
//!   restore  path                                             → "path": a copy beside the transcript, to open in another window
//!   press    key ("ctrl+w", "shift+n", "[", as in the keymap: what the key says, with what is held), typed (the letter it writes, or ""), from, to
//!              (the other end of what is selected, and the cursor: the same when nothing is)
//!              → "taken": false: do with it what is otherwise done; or true, and "do".  Only with Vim's keys and Emacs', and only while the
//!              text has the focus.  While "block" or "waits" was last true ask for every key but those that only hold; else for Escape and those with
//!              Ctrl.  With Emacs' keys ask while "mark" was last true, for every key that is not in the middle of two in a row.  Keep the keys that come before the answer, and ask for them after it, in order
//!   run      text (a command in "keys" that "actions" does not have, as "word-back"), from, to → "do".  Only while the text has the focus; elsewhere
//!              the key does what it does in a field, and "cancel" closes the find bar
//!   paste    text (what is on the clipboard) or kept: true when that is what "copy" last put there, on, count (both as they came), from, to → "do"
//!   copied                                                    → the system copied or cut something in the text, not a "copy" of ours.  Say it before the "edit" of a cut
//!   rest     from, to          → "cursor": n | null, where it belongs instead.  Ask when all of a "do" is done, and when the selection has come to rest otherwise
//!   go       to (the cursor), on (forward, not back)            → "cursor": n | null, where one was before a jump
//!              All five say "block" (the cursor covers a letter, as in Vim outside insert), "waits" (for another key) and "mark" (Emacs' is set).  "do" is a list, to be done in order:
//!              ["select",from,to]   ["change",{as "change" above}]   ["copy",text]   ["paste",on,count]: ask "paste"   ["run",id]: an action
//!              ["rows",n,select]: n rows down on the screen, or up; with "block" not at all when there is none that way
//!              ["halves",n,select]: the same with halves of what is in sight   ["find",text,on]: find it as a whole word, and go to the next or the one before   ["middle"]
//!   settings keys? ("vscode", "vim", "emacs": ask for the keymap again then),
//!            speed?, computer_colours?, step_back?, click_goes?, video?, subtitles?            → kept
//!   close    lose?                                            → "ok" when all is saved; else "error", and it is still open

use ravn_core::{keys::{self, Key, Keymap}, hands::{Do, Hands, Keys}, look::{Dress, Look, Style}, clock, engine::{Event, Why}, export::{self, cue_at, To}, find::{self, DOUBT}, import, models, project::{Error, MEDIA}, saver::{self, Done, Saver}, settings::Settings, versions, voices::{self, Voices}, waves::Waves, words::{self, fill, t}, Change, Project};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{io::{BufRead, BufReader, Write}, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::mpsc, thread, time::Duration};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Req {
    id: u64, cmd: String, data_dir: String, engine: String, models: String, system: String, path: String, languages: Vec<String>, people: usize,
    at: usize, removed: usize, text: String, from: usize, to: Value, who: usize, whole: bool, with: String, also: Vec<String>, only: Option<usize>, back: bool, on: bool,
    forget: String, time: f64, speed: Option<f64>, computer_colours: Option<bool>, step_back: Option<f64>, lose: bool, sentence: bool, click_goes: Option<bool>, video: Option<bool>, dress: Option<Dress>, spot: u8, subtitles: Option<bool>, names: std::collections::HashMap<String, Option<String>>, mac: bool, all: bool, key: String, typed: String, count: usize, keys: Option<Keys>, kept: bool,
}

/// What is looked for: the text, and the other ways of spelling it that were taken along.
fn spellings(r: &Req) -> Vec<String> { std::iter::once(&r.text).chain(&r.also).cloned().collect() }

#[derive(Clone, PartialEq, Serialize)]
struct Row { name: String, who: Option<usize>, time: String, start: f64, checked: bool, doubts: Vec<(usize, usize)>, looks: Vec<Look>, spot: u8 }

enum Msg { Line(String), Engine(u32, Event), Ended(u32), Waves(u32, Option<Event>), Learned(String, Option<Event>), Saved(Done), There(bool), Tick, Eof }

struct Open { project: Project, saver: Saver, recording: PathBuf }

struct App {
    tx: mpsc::Sender<Msg>, data: PathBuf, engine_path: PathBuf, models: PathBuf,
    open: Option<Open>, rows: Vec<Row>,
    engine: Option<Child>, run: u32, getting: bool, done: bool, told_why: bool, taken: bool, progress: Option<f64>, note: String,
    /// The outline of the sound, and who reads it.
    waves: Waves, outline: Option<Child>, reading: u32,
    /// The words heard so far, while listening for the times of a text there is.
    fitting: Option<Vec<(String, f64, f64)>>,
    voices: Voices,
    /// Whether the recording is where it should be.  Looked for now and then, and never waited for: it may be on a disk that has gone.
    there: bool, ticks: u32,
    /// Asked to close: answered when all is saved.
    closing: Option<u64>,
    /// Editing with the keys, where the cursor last came to rest, and how many steps there were when something to paste was asked for.
    hands: Hands, keymap: Keymap, stood: usize, pasting: Vec<usize>,
}

/// UTF-16 units in the first `chars` characters, and the other way.
fn wide(text: &str, chars: usize) -> usize { text.chars().take(chars).map(char::len_utf16).sum() }
fn narrow(text: &str, units: usize) -> usize {
    let mut at = 0;
    text.chars().take_while(|c| { let more = at < units; at += c.len_utf16(); more }).count()
}

const LANGUAGES: [(&str, &[&str]); 4] = [("Norwegian", &["no"]), ("English", &["en"]), ("Norwegian and English", &["no", "en"]), ("Another European language", &[])];
const TO: [(&str, To); 9] = [("word", To::Word), ("srt", To::Srt), ("vtt", To::Vtt), ("nvivo", To::Nvivo), ("nvivo_mac", To::NvivoMac), ("maxqda", To::Maxqda), ("atlas", To::Atlas), ("text", To::Text), ("markdown", To::Markdown)];

type Out = Map<String, Value>;

impl App {
    fn new(tx: mpsc::Sender<Msg>) -> App {
        App { tx, data: PathBuf::new(), engine_path: PathBuf::new(), models: PathBuf::new(), open: None, rows: Vec::new(), engine: None, run: 0, getting: false, done: false, told_why: false, taken: false, progress: None, note: String::new(), waves: Waves::default(), outline: None, reading: 0, fitting: None, voices: Voices::default(), there: false, ticks: 0, closing: None, hands: Hands::default(), keymap: Keymap::default(), stood: 0, pasting: Vec::new() }
    }

    // ---- places ----

    /// A place in the text from UTF-16 units to characters, and back.
    fn inn(&self, units: usize) -> usize { self.walk(units, |t| t.encode_utf16().count(), |t, n| narrow(t, n), |t| t.chars().count()) }
    fn out(&self, chars: usize) -> usize { self.walk(chars, |t| t.chars().count(), wide, |t| t.encode_utf16().count()) }
    fn walk(&self, mut left: usize, long: impl Fn(&str) -> usize, within: impl Fn(&str, usize) -> usize, other: impl Fn(&str) -> usize) -> usize {
        let Some(o) = &self.open else { return 0 };
        let mut at = 0;
        for (i, turn) in o.project.doc.turns.iter().enumerate() {
            let n = long(&turn.text);
            if left <= n || i + 1 == o.project.doc.turns.len() { return at + within(&turn.text, left.min(n)) }
            left -= n + 1;
            at += other(&turn.text) + 1;
        }
        at
    }
    /// Places and lengths, which come in order, from characters to UTF-16 units: through the text once.
    fn places(&self, all: &[(usize, usize)]) -> Vec<(usize, usize)> {
        let Some(o) = &self.open else { return Vec::new() };
        let mut letters = o.project.doc.turns.iter().flat_map(|t| t.text.chars().chain(['\n'])).map(char::len_utf16);
        let (mut at, mut units) = (0, 0);
        let mut to = |place: usize| { while at < place { units += letters.next().unwrap_or(0); at += 1 } units };
        all.iter().map(|&(a, n)| { let from = to(a); (from, to(a + n) - from) }).collect()
    }

    // ---- what the app is told ----

    /// Do something to the document and say what that changes on screen.
    fn change(&mut self, out: &mut Out, f: impl FnOnce(&mut Project) -> Option<Change>, cursor: bool) -> bool {
        let Some(change) = self.changed(f, cursor) else { return false };
        out.insert("change".into(), change);
        self.show(out);
        true
    }
    fn changed(&mut self, f: impl FnOnce(&mut Project) -> Option<Change>, cursor: bool) -> Option<Value> {
        // Lengths are of the text as it was, places of a text whose beginning is the same in both.
        let before = self.open.as_ref().map(|o| o.project.doc.turns.iter().map(|t| t.text.clone()).collect::<Vec<_>>());
        let c = self.open.as_mut().and_then(|o| f(&mut o.project))?;
        let removed = before.map_or(0, |t| units_between(&t, c.at, c.at + c.removed));
        if let Some(o) = &mut self.open { o.saver.changed() }
        // What is heard, and how something looks, leaves the cursor and what the keys remember alone.
        if cursor {
            self.hands.changed(&c);
            self.stood = c.cursor;
        }
        let to = if cursor { Some(self.out(c.cursor)) } else { None };
        Some(json!({ "at": self.out(c.at), "removed": removed, "text": c.inserted, "cursor": to }))
    }
    fn undo(&mut self, how: fn(&mut Project) -> Option<Change>) -> Option<Value> {
        let mut at = None;
        let mut change = self.changed(|p| how(p).inspect(|c| at = Some(c.clone())), true)?;
        if let Some(c) = at { change["cursor"] = json!(self.out(self.hands.undone(&c))) }
        Some(change)
    }

    /// Do what the keys mean, as far as it is done here, and tell the app the rest.  What has changed after each of these numbers of steps, or
    /// from now on, is one step to undo.
    fn perform(&mut self, all: Vec<Do>, runs: Vec<usize>, out: &mut Out) {
        let now = self.open.as_mut().map_or(0, |o| o.project.doc.begin());
        let runs = if runs.is_empty() { vec![now] } else { runs };
        let mut list: Vec<Value> = Vec::new();
        for d in all {
            let told = match d {
                Do::Edit(at, gone, new) => self.changed(|p| Some(p.doc.edit(at, gone, &new)), true).map(|c| json!(["change", c])),
                Do::Run("undo") => self.undo(Project::undo).map(|c| json!(["change", c])),
                Do::Run("redo") => self.undo(Project::redo).map(|c| json!(["change", c])),
                Do::Run(id) => Some(json!(["run", id])),
                Do::Select(a, z) => Some(json!(["select", self.out(a), self.out(z)])),
                Do::Copy(text) => { if let Some(o) = &mut self.open { o.project.doc.copied() } Some(json!(["copy", text])) }
                Do::Paste(after, n) => { self.pasting.clone_from(&runs); Some(json!(["paste", after, n])) }
                Do::Rows(n, on) => Some(json!(["rows", n, on])),
                Do::Halves(n, on) => Some(json!(["halves", n, on])),
                Do::Find(text, on) => Some(json!(["find", text, on])),
                Do::Middle => Some(json!(["middle"])),
            };
            list.extend(told);
        }
        let changed = list.iter().any(|d| d[0] == "change");
        if let Some(o) = self.open.as_mut() { o.project.doc.one_step_since(&runs) }
        out.insert("do".into(), json!(list));
        if changed { self.show(out) }
    }
    /// What the hands need: "press", "run", "paste", "rest" and "go".
    fn hands(&mut self, r: &Req, out: &mut Out) -> Result<(), String> {
        let selected = (self.inn(r.from), self.inn(r.to.as_u64().unwrap_or(r.from as u64) as usize));
        let doc = &self.open.as_ref().ok_or("nothing is open")?.project.doc;
        match r.cmd.as_str() {
            "press" => {
                let key = Key::parse(&r.key, r.mac);
                let theirs = key.as_ref().is_none_or(|k| !self.hands.waits() && self.keymap.theirs(k));
                let does = key.filter(|_| !theirs).and_then(|k| self.hands.press(doc, &k, r.typed.chars().next(), selected));
                out.insert("taken".into(), json!(does.is_some()));
                if let Some(does) = does { let runs = self.hands.left(); self.perform(does, runs, out) }
            }
            "run" => { let does = self.hands.run(doc, &r.text, selected); self.perform(does, vec![], out) }
            "paste" => {
                let does = self.hands.paste(doc, Some(r.text.as_str()).filter(|_| !r.kept), r.on, r.count.max(1), selected);
                let runs = std::mem::take(&mut self.pasting);
                self.perform(does, runs, out)
            }
            rest_or_go => {
                self.hands.places.went(doc, self.stood, selected.1);
                let to = if rest_or_go == "rest" { self.hands.rest(doc, selected) } else if r.on { self.hands.places.on(selected.1) } else { self.hands.places.back(selected.1) };
                self.stood = to.unwrap_or(selected.1);
                out.insert("cursor".into(), json!(to.map(|n| self.out(n))));
            }
        }
        out.insert("block".into(), json!(self.hands.block()));
        out.insert("waits".into(), json!(self.hands.waits()));
        out.insert("mark".into(), json!(self.hands.marked()));
        Ok(())
    }

    /// The rows that are not as they were, and the state.
    fn show(&mut self, out: &mut Out) {
        let now = self.rows();
        let same = now.iter().zip(&self.rows).take_while(|(a, b)| a == b).count();
        let tail = now[same..].iter().rev().zip(self.rows[same..].iter().rev()).take_while(|(a, b)| a == b).count();
        if same + tail < now.len().max(self.rows.len()) { out.insert("rows".into(), json!({ "from": same, "removed": self.rows.len() - same - tail, "rows": now[same..now.len() - tail] })); }
        self.rows = now;
        out.insert("state".into(), self.state());
    }

    fn rows(&self) -> Vec<Row> {
        let Some(o) = &self.open else { return Vec::new() };
        let (p, mut before) = (&o.project, None);
        p.doc.turns.iter().enumerate().map(|(i, turn)| {
            let same = i > 0 && before == turn.speaker;
            before = turn.speaker;
            Row {
                name: turn.speaker.filter(|_| !same).and_then(|s| p.doc.speakers.get(s)).map(|s| s.name.clone()).unwrap_or_default(),
                who: turn.speaker, time: if p.untimed { String::new() } else { clock(turn.starts()) }, start: turn.starts(), checked: p.checked > 0.0 && turn.ends() <= p.checked + 0.01,
                doubts: turn.words.iter().filter(|w| (0.0..DOUBT).contains(&w.sure)).map(|w| { let a = wide(&turn.text, w.at); (a, wide(&turn.text, w.at + w.len) - a) }).collect(),
                looks: turn.looks.iter().map(|l| { let a = wide(&turn.text, l.at); Look { at: a, len: wide(&turn.text, l.at + l.len) - a, style: l.style } }).collect(), spot: turn.spot,
            }
        }).collect()
    }

    fn state(&self) -> Value {
        let Some(o) = &self.open else { return Value::Null };
        let p = &o.project;
        let doubtful: usize = self.rows.iter().map(|r| r.doubts.len()).sum();
        let listening = self.engine.is_some();
        let mut note = Vec::new();
        if listening && !self.note.is_empty() { note.push(self.note.clone()) }
        else if listening && p.duration > 0.0 { note.push(fill("Transcribing: {now} of {all}", &[("now", &clock(p.heard)), ("all", &clock(p.duration))])) }
        if p.checked > 0.0 && !p.untimed { note.push(fill("Checked to {time}", &[("time", &clock(p.checked))])) }
        let there = self.there;
        let banner = if let Some(why) = &o.saver.failed { json!({ "text": fill("Not saved: {why}. Ravn keeps trying.", &[("why", why)]), "button": null, "does": null }) }
            else if p.media.as_os_str().is_empty() { json!({ "text": t("This text has no recording yet."), "button": t("Choose one…"), "does": "recording" }) }
            else if !there { json!({ "text": t("The recording is not where it was. The text is here."), "button": t("Locate…"), "does": "recording" }) }
            else if p.untimed && !listening { json!({ "text": t("This text has no times yet. Ravn can find them in the recording."), "button": t("Auto-sync"), "does": "fit" }) }
            else if !listening && !p.finished { json!({ "text": fill("Transcribed to {time}.", &[("time", &clock(p.heard))]), "button": t("Go on"), "does": "listen" }) }
            else { Value::Null };
        json!({
            "title": o.saver.path.file_stem().unwrap_or_default().to_string_lossy(), "path": o.saver.path.to_string_lossy(), "recording": there.then(|| o.recording.to_string_lossy()), "duration": p.duration,
            "speakers": p.doc.speakers.iter().map(|s| s.same_as.is_none().then_some(&s.name)).collect::<Vec<_>>(), "known": p.doc.speakers.iter().map(|s| voices::named(&s.name).then(|| self.voices.knows(&s.name))).collect::<Vec<_>>(), "note": note.join("  ·  "), "progress": self.progress.filter(|_| listening), "banner": banner,
            "undo": p.doc.can_undo(), "redo": p.doc.can_redo(), "doubtful": doubtful, "unsaved": o.saver.unsaved(), "pins": p.doc.pins, "dress": p.dress, "not_timed": p.not_timed().map(t),
        })
    }

    // ---- what the app asks ----

    fn hello(&mut self, r: &Req, out: &mut Out) {
        self.data = PathBuf::from(&r.data_dir);
        let here = std::env::current_exe().unwrap_or_default();
        self.engine_path = if r.engine.is_empty() { here.with_file_name(if cfg!(windows) { "ravn-engine.exe" } else { "ravn-engine" }) } else { r.engine.clone().into() };
        self.models = if r.models.is_empty() { self.data.join("models") } else { r.models.clone().into() };
        words::set(&self.data, &words::choose(&self.data, "", if r.system.is_empty() { "en" } else { &r.system }));
        self.voices = Voices::load(&self.data);
        let settings = Settings::load(&self.data);
        let recent: Vec<Value> = settings.recent.iter().filter(|p| p.exists()).take(8).map(|p| json!({ "path": p, "name": p.file_stem().unwrap_or_default().to_string_lossy(), "folder": p.parent() })).collect();
        out.insert("words".into(), json!(words::all()));
        out.insert("language".into(), json!(words::language()));
        out.insert("exports".into(), TO.iter().map(|(to, e)| { let (name, about) = e.says(); json!({ "to": to, "name": t(name), "about": t(about), "extension": e.extension(), "needs_times": e.needs_times() }) }).collect());
        out.insert("media".into(), json!(MEDIA));
        out.insert("imports".into(), json!(import::KINDS));
        out.insert("folders".into(), json!({ "models": self.models, "versions": self.data.join("versions") }));
        out.insert("languages".into(), LANGUAGES.iter().map(|(name, codes)| json!({ "name": t(name), "codes": codes })).collect());
        out.insert("settings".into(), json!(settings));
        out.insert("recent".into(), json!(recent));
    }

    fn open(&mut self, r: &Req, out: &mut Out) -> Result<(), String> {
        if self.open.is_some() { return Err("one transcript, one service".into()) }
        let path = plain(Path::new(&r.path));
        let is = |end: &str| path.extension().is_some_and(|e| e.eq_ignore_ascii_case(end));
        if import::is(&path) {
            let (project, saver) = import::beside(&path).ok_or_else(|| t("Ravn found no transcript in this file."))?;
            let recording = project.recording(&saver.path);
            self.opened(Open { project, saver, recording }, out);
            return Ok(());
        }
        if import::is_other_text(&path) { return Err(t("Ravn cannot read this kind of file. Save it as Word (.docx) or plain text, and import that.")) }
        let file = if is("ravn") { path.clone() } else { Project::beside(&path) };
        if !file.exists() {
            if is("ravn") { return Err(fill("The file cannot be opened: {why}", &[("why", &path.display())])) }
            out.insert("ask".into(), json!({ "name": path.file_name().unwrap_or_default().to_string_lossy(), "languages": Settings::load(&self.data).languages }));
            return Ok(());
        }
        let project = Project::load(&file).map_err(|e| match e {
            Error::Newer => t("This transcript was made with a newer Ravn. Update Ravn to open it."),
            Error::NotOurs => t("This file is not a transcript Ravn can read. It is left as it is."),
            Error::Disk(why) => fill("The file cannot be opened: {why}", &[("why", &why)]),
        })?;
        let recording = project.recording(&file);
        self.opened(Open { project, saver: Saver::new(file), recording }, out);
        Ok(())
    }

    fn opened(&mut self, mut open: Open, out: &mut Out) {
        open.saver.versions = Some(self.data.join("versions"));
        if open.saver.path.exists() { Settings::opened(&self.data, &open.saver.path) }
        let (cursor, time, text) = (open.project.cursor, open.project.time, open.project.doc.text());
        self.there = open.recording.is_file();
        self.open = Some(open);
        out.insert("opened".into(), json!({ "text": text, "cursor": self.out(cursor), "time": time, "speed": Settings::load(&self.data).speed }));
        self.show(out);
    }

    fn begin(&mut self, r: &Req, out: &mut Out) -> Result<(), String> {
        if self.open.is_some() { return Err("one transcript, one service".into()) }
        let recording = plain(Path::new(&r.path));
        Settings::change(&self.data, |s| s.languages = r.languages.clone());
        // Another window may have written it down while this one asked.
        let file = Project::beside(&recording);
        if file.exists() { return self.open(r, out) }
        let mut project = Project::new(&recording, 0.0);
        (project.languages, project.people) = (r.languages.clone(), r.people);
        let saver = Saver::first(file);
        self.opened(Open { project, saver, recording }, out);
        self.listen(out);
        Ok(())
    }

    fn turns(&self, r: &Req) -> std::ops::RangeInclusive<usize> {
        let (a, z) = (self.inn(r.from), self.inn(r.to.as_u64().unwrap_or(r.from as u64) as usize));
        self.open.as_ref().map_or(0..=0, |o| o.project.doc.place(a).0..=o.project.doc.place(z).0)
    }

    /// Answer a request.  `None`: the answer comes later.
    fn answer(&mut self, r: &Req) -> Option<Value> {
        let mut out = Out::new();
        let result = self.request(r, &mut out);
        if r.cmd == "close" && result.is_ok() && self.closing.is_some() { return None }
        out.insert("id".into(), json!(r.id));
        out.insert("ok".into(), json!(result.is_ok()));
        if let Err(why) = result { out.insert("error".into(), json!(why)); }
        Some(Value::Object(out))
    }

    fn request(&mut self, r: &Req, out: &mut Out) -> Result<(), String> {
        match r.cmd.as_str() {
            "voices" => {
                self.voices = if r.forget.is_empty() { Voices::load(&self.data) } else { Voices::change(&self.data, |v| v.forget(&r.forget)).map_err(|e| saver::why(&e))? };
                out.insert("voices".into(), json!(self.voices.names()));
                if self.open.is_some() { self.show(out) }
                return Ok(());
            }
            "hello" => { self.hello(r, out); return Ok(()) }
            "open" => return self.open(r, out),
            "begin" => return self.begin(r, out),
            // The app says which cannot be done now (null), and what others are called now.
            "actions" => {
                let map = Keymap::load(&self.data.join(keys::FILE), r.mac, Settings::load(&self.data).keys).0;
                let found = keys::find(&r.text, &|a| match r.names.get(a.id) { Some(n) => n.clone(), None if a.open && self.open.is_none() && !r.all => None, None => Some(t(a.title)) });
                out.insert("actions".into(), found.into_iter().map(|(a, name)| json!({ "id": a.id, "name": name, "key": map.shown(a.id) })).collect());
                return Ok(());
            }
            "keymap" => {
                let path = self.data.join(keys::FILE);
                if r.on { keys::make_file(&path).map_err(|e| fill("The file for your keys could not be made: {why}", &[("why", &e)]))? }
                let keys = Settings::load(&self.data).keys;
                if self.hands.keys() != keys { self.hands = Hands::new(keys) }
                let (map, wrong) = Keymap::load(&path, r.mac, self.hands.keys());
                out.insert("chosen".into(), json!(self.hands.keys()));
                out.insert("sets".into(), json!(Keys::ALL));
                out.insert("block".into(), json!(self.hands.block()));
                out.insert("path".into(), json!(path));
                out.insert("keys".into(), map.all().map(|(key, id)| json!([key, id])).collect());
                out.insert("shown".into(), json!(keys::ACTIONS.iter().map(|a| (a.id, map.shown(a.id))).collect::<std::collections::BTreeMap<_, _>>()));
                if let Some(first) = wrong.first() { out.insert("toast".into(), json!(first)); }
                self.keymap = map;
                return Ok(());
            }
            "settings" => {
                Settings::change(&self.data, |s| {
                    if let Some(v) = r.keys { s.keys = v }
                    if let Some(v) = r.speed { s.speed = v.clamp(0.5, 2.0) }
                    if let Some(v) = r.computer_colours { s.computer_colours = v }
                    if let Some(v) = r.click_goes { s.click_goes = v }
                    if let Some(v) = r.video { s.video = v }
                    if let Some(v) = r.subtitles { s.subtitles = v }
                    if let Some(v) = r.step_back { s.step_back = v.clamp(0.0, 10.0) }
                });
                return Ok(());
            }
            "close" if self.open.is_none() => return Ok(()),
            _ if self.open.is_none() => return Err("nothing is open".into()),
            _ => {}
        }
        let at = self.inn(r.at);
        let o = self.open.as_ref().expect("looked at above");
        match r.cmd.as_str() {
            "edit" => {
                let end = self.inn(r.at + r.removed);
                if let Some(o) = &self.open { self.hands.typed(&o.project.doc, at, end - at) }
                self.change(out, |p| Some(p.doc.typed(at, end - at, &r.text)), true);
            }
            "style" => {
                let style = if r.text.is_empty() { None } else { Some(Style::of(&r.text).ok_or_else(|| format!("no style {:?}", r.text))?) };
                let (from, to) = (self.inn(r.from), self.inn(r.to.as_u64().unwrap_or(r.from as u64) as usize));
                self.change(out, |p| Some(p.doc.style(from, to, style, from)).filter(|c| c.looks.is_some()), false);
            }
            "dress" => if let Some(d) = r.dress {
                let o = self.open.as_mut().expect("looked at above");
                o.project.dress = d.sized(d.size);
                Settings::change(&self.data, |s| s.dress = o.project.dress);
                o.saver.changed();
                self.show(out);
            }
            "undo" | "redo" => if let Some(change) = self.undo(if r.cmd == "undo" { Project::undo } else { Project::redo }) {
                out.insert("change".into(), change);
                self.show(out);
            },
            "copied" => if let Some(o) = &mut self.open { o.project.doc.copied() },
            "press" | "run" | "paste" | "rest" | "go" => return self.hands(r, out),
            "put" => {
                let (turns, cursor) = (self.turns(r), self.inn(r.from));
                self.change(out, |p| Some(p.doc.put(turns, r.spot, cursor)).filter(|c| c.looks.is_some()), false);
            }
            "subtitle" => { out.insert("subtitle".into(), json!(Some(r.time).filter(|_| !o.project.untimed).and_then(|t| cue_at(&o.project.doc, t + ravn_core::doc::NEARLY)).map(|c| json!({ "lines": c.markup(), "spot": c.spot, "until": c.end })))); }
            "speaker" => {
                if r.who >= o.project.doc.speakers.len() { out.insert("toast".into(), json!(fill("There is no speaker {n}. Click in the margin to add one.", &[("n", &(r.who + 1))]))); return Ok(()) }
                let (turns, cursor) = (self.turns(r), self.inn(r.from));
                self.change(out, |p| Some(p.doc.set_speaker(turns, Some(r.who), cursor)), false);
            }
            "somebody" => {
                if r.text.trim().is_empty() { return Ok(()) }
                let (turns, cursor) = (self.turns(r), self.inn(r.from));
                self.change(out, |p| { let who = p.doc.speaker_named(&r.text); Some(p.doc.set_speaker(turns, Some(who), cursor)) }, false);
            }
            "rename" => { if r.who < o.project.doc.speakers.len() { self.change(out, |p| Some(p.doc.rename_speaker(r.who, &r.text, 0)), false); } }
            "find" => {
                let doc = &o.project.doc;
                if let Some((time, place)) = find::time(&r.text).and_then(|time| doc.word_from(time).and_then(|(turn, w)| doc.span(turn, w)).map(|p| (time, p))) {
                    out.insert("time".into(), json!(time));
                    out.insert("places".into(), json!(self.places(&[place])));
                    out.insert("also".into(), json!([]));
                } else {
                    out.insert("places".into(), json!(self.places(&find::any(doc, &spellings(&r), r.whole))));
                    out.insert("also".into(), json!(find::alike(doc, &r.text)));
                }
            }
            "replace" => {
                let mut all = find::any(&o.project.doc, &spellings(&r), r.whole);
                if let Some(only) = r.only { let only = self.inn(only); all.retain(|p| p.0 == only) }
                out.insert("count".into(), json!(all.len()));
                let Some(&(first, _)) = all.first() else { return Ok(()) };
                let cursor = if r.only.is_some() { first + r.with.chars().count() } else { first };
                self.change(out, |p| Some(p.doc.replace_all(&all, &r.with, cursor)), true);
            }
            "doubt" => {
                let all = find::doubtful(&o.project.doc, DOUBT);
                let to = if r.back { all.iter().rev().find(|d| d.0 < at).or(all.last()) } else { all.iter().find(|d| d.0 > at).or(all.first()) };
                out.insert("place".into(), json!(to.map(|p| self.places(&[*p])[0])));
                if to.is_none() {
                    let silent = o.project.doc.turns.iter().flat_map(|t| &t.words).any(|w| w.sure < 0.0);
                    out.insert("toast".into(), json!(t(if silent { "The Norwegian model does not say which words it is unsure of." } else { "No doubtful words are left. The model can still be wrong where it was sure." })));
                }
            }
            "check" => {
                let o = self.open.as_mut().expect("looked at above");
                let (turn, turns) = (o.project.doc.place(at).0, &o.project.doc.turns);
                if let Some(t) = turns.get(turn) { o.project.checked = if r.on { t.ends() } else if turn == 0 { 0.0 } else { turns[turn - 1].ends() } }
                o.saver.changed();
                self.show(out);
            }
            "said" => {
                let found = o.project.doc.word_at_time(r.time + ravn_core::doc::NEARLY).filter(|_| !o.project.untimed).and_then(|(t, w)| Some((o.project.doc.span(t, w)?, &o.project.doc.turns[t].words[w])));
                out.insert("place".into(), json!(found.map(|(p, _)| self.places(&[p])[0])));
                out.insert("times".into(), json!(found.map(|(_, w)| (w.start, w.end))));
            }
            "time" => { out.insert("time".into(), if o.project.untimed { Value::Null } else { json!(if r.sentence { o.project.doc.sentence_at(at) } else { o.project.doc.time_at(at) }) }); }
            "shift" | "tie" => {
                if let Some(why) = o.project.not_timed() { return Err(t(why)) }
                let some = r.to.as_u64().filter(|&to| to as usize > r.from);
                let (turns, cursor) = (some.map(|_| self.turns(r)), self.inn(r.from));
                let o = self.open.as_mut().expect("looked at above");
                let done = if r.cmd == "tie" { o.project.said_now(at, r.time) } else { o.project.shift(turns, r.time, cursor) != 0.0 };
                if done { o.saver.changed(); self.show(out) }
                else if r.cmd == "tie" { out.insert("toast".into(), json!(t("That does not fit the other sync points"))); }
                else if some.is_some() { out.insert("toast".into(), json!(t("No more room between the turns"))); }
            }
            "place" => {
                let o = self.open.as_mut().expect("looked at above");
                // Kept with the next change, or when the window closes: looking around is no reason to write to the disk.
                (o.project.cursor, o.project.time) = (at, r.time);
            }
            "waves" => self.read_waves(),
            "fit" => {
                if !o.recording.is_file() { return Err(t("Ravn needs the recording to find the times.")) }
                if self.engine.is_some() { return Err(t("Ravn is still writing. It can find the times when it is done.")) }
                if r.languages.is_empty() && o.project.languages.is_empty() {
                    out.insert("ask".into(), json!({ "name": o.recording.file_name().unwrap_or_default().to_string_lossy(), "languages": Settings::load(&self.data).languages }));
                    return Ok(());
                }
                if !r.languages.is_empty() { if let Some(o) = &mut self.open { o.project.languages = r.languages.clone() } Settings::change(&self.data, |s| s.languages = r.languages.clone()) }
                self.fitting = Some(Vec::new());
                self.listen(out);
            }
            "know" => {
                let Some(name) = o.project.doc.speakers.get(r.who).map(|s| s.name.clone()) else { return Ok(()) };
                if r.on { let said = o.project.doc.said_by(r.who); self.learn(name, &said)? }
                else { self.voices = Voices::change(&self.data, |v| v.forget(&name)).map_err(|e| saver::why(&e))? }
                self.show(out);
            }
            "quote" => { out.insert("text".into(), json!(export::quote(&o.project, self.inn(r.from), self.inn(r.to.as_u64().unwrap_or(0) as usize)))); }
            "export" => {
                let to = TO.iter().find(|(n, _)| Some(*n) == r.to.as_str()).ok_or("no such export")?.1;
                let title = o.saver.path.file_stem().unwrap_or_default().to_string_lossy();
                ravn_core::write_atomic(Path::new(&r.path), &export::export(&o.project, to, &title)?).map_err(|e| fill("Not saved: {why}", &[("why", &ravn_core::saver::why(&e))]))?;
            }
            "listen" => { self.fitting = None; self.listen(out) },
            "download" => self.start("--get", out),
            "stop" => { self.fitting = None; self.stop(); self.show(out) }
            "recording" => {
                let o = self.open.as_mut().expect("looked at above");
                // Another one has a length of its own.  The waves tell it.
                if o.recording.is_file() && o.recording != Path::new(&r.path) { o.project.duration = 0.0 }
                (o.recording, o.project.media) = (r.path.clone().into(), r.path.clone().into());
                self.there = o.recording.is_file();
                o.saver.changed();
                self.show(out);
            }
            "versions" => { out.insert("versions".into(), versions::all(&self.data.join("versions"), &o.saver.path).into_iter().map(|(when, path)| json!({ "when": when, "path": path })).collect()); }
            "restore" => {
                let to = saver::free(&o.saver.path);
                std::fs::copy(&r.path, &to).map_err(|e| fill("Not saved: {why}", &[("why", &ravn_core::saver::why(&e))]))?;
                out.insert("path".into(), json!(to));
            }
            "close" => {
                self.stop();
                self.stop_waves();
                if r.lose { self.open = None; return Ok(()) }
                let o = self.open.as_mut().expect("looked at above");
                if let Some(why) = o.saver.failed.take() { return Err(fill("{why}. If you close now, they are lost.", &[("why", &why)])) }
                // Where the user was is worth keeping, even when nothing was typed.
                if o.saver.path.exists() { o.saver.moved() }
                if o.saver.unsaved() { self.closing = Some(r.id); self.save() }
            }
            other => return Err(format!("no such request: {other}")),
        }
        Ok(())
    }

    // ---- saving ----

    fn save(&mut self) {
        let Some(job) = self.open.as_mut().and_then(|o| o.saver.begin(&o.project)) else { return };
        let tx = self.tx.clone();
        thread::spawn(move || { let _ = tx.send(Msg::Saved(job.run())); });
    }

    fn saved(&mut self, done: Done) -> Vec<Value> {
        let Some(o) = &mut self.open else { return Vec::new() };
        let was = o.saver.failed.is_some();
        let moved = o.saver.end(done);
        let (path, failed, unsaved) = (o.saver.path.clone(), o.saver.failed.clone(), o.saver.unsaved());
        let mut out = Out::new();
        if moved { out.insert("toast".into(), json!(t("Another program has changed this file. Yours is saved beside it, under a name of its own."))); }
        if failed.is_none() && Settings::load(&self.data).recent.first() != Some(&path) { Settings::opened(&self.data, &path) }
        if let Some(id) = self.closing {
            if let Some(why) = failed { self.closing = None; return vec![json!({ "id": id, "ok": false, "error": fill("{why}. If you close now, they are lost.", &[("why", &why)]) })] }
            if unsaved { self.save(); return Vec::new() }
            (self.closing, self.open) = (None, None);
            return vec![json!({ "id": id, "ok": true })];
        }
        if moved || was != failed.is_some() || !unsaved { out.insert("event".into(), json!("saved")); self.show(&mut out); vec![Value::Object(out)] } else { Vec::new() }
    }

    // ---- the engine ----

    fn stop(&mut self) { self.run += 1; (self.progress, self.note) = (None, String::new()); if let Some(mut c) = self.engine.take() { let _ = c.kill(); let _ = c.wait(); } }

    /// Transcribe what is left; if models are missing, take those Elg has, and ask for the rest.
    fn listen(&mut self, out: &mut Out) {
        let Some(o) = &self.open else { return };
        let missing = models::missing(&self.models, &o.project.languages);
        if missing.is_empty() { return self.start("", out) }
        if models::beside(&self.models).is_some() && !std::mem::replace(&mut self.taken, true) { return self.start("--take", out) }
        out.insert("download".into(), json!({ "size": words::amount(missing.iter().map(|f| f.size).sum(), &words::language()) }));
        self.show(out);
    }

    /// Run the engine: to listen, or to get its models and then listen.
    fn start(&mut self, how: &str, out: &mut Out) {
        self.stop();
        let Some(o) = &self.open else { return };
        let mut c = Command::new(&self.engine_path);
        if how.is_empty() { let (from, people) = if self.fitting.is_some() { (0.0, 1) } else { (o.project.heard, o.project.people) }; c.arg(&o.recording).args(["--from", &from.to_string(), "--speakers", &people.to_string()]);
        self.voices = Voices::load(&self.data);
        if self.fitting.is_none() && !self.voices.is_empty() { c.arg("--know"); }
        if from > 0.0 { c.args(["--so-far", &o.project.doc.so_far()]); } } else { c.arg(how); }
        c.arg("--models").arg(&self.models).args(["--languages", &o.project.languages.join(",")]);
        quiet(&mut c);
        match c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
            Err(_) => { out.insert("toast".into(), json!(t("The part of Ravn that listens is missing. Install Ravn again."))); }
            Ok(mut child) => {
                let (from, tx, run) = (child.stdout.take().expect("asked for"), self.tx.clone(), self.run);
                (self.engine, self.getting, self.done, self.told_why, self.progress) = (Some(child), !how.is_empty(), false, false, Some(0.0));
                thread::spawn(move || {
                    for line in BufReader::new(from).lines().map_while(Result::ok) { if let Ok(e) = serde_json::from_str(&line) { if tx.send(Msg::Engine(run, e)).is_err() { return } } }
                    let _ = tx.send(Msg::Ended(run));
                });
            }
        }
        self.show(out);
    }

    fn heard(&mut self, e: Event) -> Value {
        let mut out = Out::new();
        out.insert("event".into(), json!("engine"));
        if self.fitting.is_some() && !self.getting { return self.heard_time(e, out) }
        match e {
            Event::Opened { duration } => { if let Some(o) = &mut self.open { o.project.duration = duration } self.note = t("Listening for who is speaking…") }
            Event::Waves { .. } => {}
            // Later parts of a long recording: how far it is written says more.
            Event::Voices { done } => if self.open.as_ref().is_some_and(|o| o.project.heard == 0.0) { self.progress = Some(done * 0.15) },
            Event::Like { voices } => if let Some(o) = &mut self.open {
                let names = o.project.doc.known(self.voices.whose(&voices));
                if !names.is_empty() { out.insert("toast".into(), json!(fill("Known by voice: {names}", &[("names", &names.join(", "))]))); }
            },
            Event::Fetching { done, all } => {
                self.progress = Some(done as f64 / all.max(1) as f64);
                let said = |n| words::amount(n, &words::language());
                self.note = fill("Downloading speech models: {done} of {all}", &[("done", &said(done)), ("all", &said(all))]);
            }
            Event::Turn { turn, heard } => {
                self.note.clear();
                if let Some(o) = &self.open { self.progress = Some(0.15 + 0.85 * heard / o.project.duration.max(1.0)) }
                self.change(&mut out, |p| { p.heard = heard; Some(p.doc.hear(turn, |n| fill("Speaker {n}", &[("n", &n)]))) }, false);
            }
            Event::Done => {
                self.done = true;
                if !self.getting {
                    let some = self.open.as_mut().is_some_and(|o| { (o.project.finished, o.project.heard) = (true, o.project.duration); o.saver.changed(); !o.project.doc.turns.is_empty() });
                    out.insert("toast".into(), json!(t(if some { "Transcription finished" } else { "No speech was found in this recording." })));
                }
            }
            Event::Failed { why } => {
                self.told_why = true;
                out.insert("toast".into(), json!(t(match why {
                    Why::Unreadable => "The recording cannot be read.",
                    Why::UnknownFormat => "Ravn does not know this kind of file. Save it as MP3, M4A or WAV and try again.",
                    Why::NoSound => "There is no sound in this file.",
                    Why::Models => "A speech model is damaged or missing.",
                    Why::Offline => "The speech models could not be downloaded. Is there a connection? What has come is kept.",
                    Why::Full => "There is no room for the speech models on this disk. What has come is kept.",
                })));
            }
        }
        if !out.contains_key("state") { self.show(&mut out) }
        Value::Object(out)
    }

    /// What is heard while looking for times: nothing of it is put in the text.
    fn heard_time(&mut self, e: Event, mut out: Out) -> Value {
        let Some(o) = &mut self.open else { return Value::Object(out) };
        match e {
            Event::Opened { duration } => o.project.duration = duration,
            Event::Turn { turn, heard } => {
                if let Some(all) = &mut self.fitting { all.extend(turn.words.iter().map(|w| (turn.word(w).to_string(), w.start, w.end))) }
                self.progress = Some(heard / o.project.duration.max(1.0));
                self.note = fill("Syncing: {now} of {all}", &[("now", &clock(heard)), ("all", &clock(o.project.duration))]);
            }
            Event::Done => {
                self.done = true;
                let fits = o.project.fit(&self.fitting.take().unwrap_or_default());
                if fits { o.saver.changed() }
                out.insert("toast".into(), json!(t(if fits { "Text and recording are in sync" } else { "Too little of the text is said in this recording. Is it the right one? Nothing was changed." })));
            }
            Event::Failed { why } => { self.fitting = None; return self.heard(Event::Failed { why }) }
            _ => return Value::Object(out),
        }
        self.show(&mut out);
        Value::Object(out)
    }

    /// Have the engine say what a voice is like, from what is said in these stretches.
    fn learn(&mut self, name: String, said: &[(f64, f64)]) -> Result<(), String> {
        let o = self.open.as_ref().filter(|o| o.recording.is_file()).ok_or_else(|| t("Ravn needs the recording to learn a voice."))?;
        if o.project.untimed { return Err(t("Find the time of each word first. Then Ravn knows where to listen.")) }
        let mut c = Command::new(&self.engine_path);
        c.arg("--voice").arg(&o.recording).arg("--models").arg(&self.models).args(["--at", &voices::places(said)]);
        quiet(&mut c);
        let mut child = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| t("A part of Ravn is missing. Install it again."))?;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let said = BufReader::new(child.stdout.take().expect("asked for")).lines().map_while(Result::ok).filter_map(|l| serde_json::from_str(&l).ok()).find(|e| matches!(e, Event::Like { .. } | Event::Failed { .. }));
            let _ = child.wait();
            let _ = tx.send(Msg::Learned(name, said));
        });
        Ok(())
    }
    fn learned(&mut self, name: String, e: Option<Event>) -> Value {
        let said = match voices::learned(&self.data, &name, e) { Ok((v, said)) => { self.voices = v; said } Err(said) => said };
        let mut out = Out::new();
        out.insert("event".into(), json!("engine"));
        out.insert("toast".into(), json!(said));
        if self.open.is_some() { self.show(&mut out) }
        Value::Object(out)
    }

    /// Have the engine say how loud the recording is all the way through.
    fn read_waves(&mut self) {
        self.stop_waves();
        self.waves = Waves::default();
        let Some(o) = self.open.as_ref().filter(|o| o.recording.is_file()) else { return };
        let mut c = Command::new(&self.engine_path);
        c.arg("--waves").arg(&o.recording);
        quiet(&mut c);
        let Ok(mut child) = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return };
        let (from, tx, run) = (child.stdout.take().expect("asked for"), self.tx.clone(), self.reading);
        self.outline = Some(child);
        thread::spawn(move || {
            for line in BufReader::new(from).lines().map_while(Result::ok) { if let Ok(e) = serde_json::from_str(&line) { if tx.send(Msg::Waves(run, Some(e))).is_err() { return } } }
            let _ = tx.send(Msg::Waves(run, None));
        });
    }
    fn stop_waves(&mut self) { self.reading += 1; if let Some(mut c) = self.outline.take() { let _ = c.kill(); let _ = c.wait(); } }
    fn heard_waves(&mut self, e: Option<Event>) -> Vec<Value> {
        let mut out = Vec::new();
        match e {
            Some(Event::Waves { at, letters }) => { self.waves.add(at, &letters); out.push(json!({ "event": "waves", "from": at, "heights": self.waves.heights(at), "done": false })) }
            Some(_) => {}
            None => {
                self.stop_waves();
                if self.waves.is_empty() { return out }
                // All of it again, now that it is known how loud the loudest of it is.
                out.push(json!({ "event": "waves", "from": 0, "heights": self.waves.heights(0), "done": true }));
                // A text from elsewhere does not say how long its recording is.
                let long = self.waves.len() as f64 / ravn_core::waves::A_SECOND as f64;
                if let Some(o) = self.open.as_mut().filter(|o| long > o.project.duration) { o.project.duration = long; out.push(json!({ "event": "engine", "state": self.state() })) }
            }
        }
        out
    }

    fn ended(&mut self) -> Value {
        let (then, broke) = (self.getting && self.done, !self.done && !self.told_why);
        if !then { self.fitting = None }
        self.stop();
        let mut out = Out::new();
        out.insert("event".into(), json!("engine"));
        if then { self.listen(&mut out) } else { self.show(&mut out) }
        if broke { out.insert("toast".into(), json!(t("The part of Ravn that listens stopped by itself. What it wrote is here, and it can go on."))); }
        Value::Object(out)
    }

    /// What comes of a message, to be said in this order.
    fn take(&mut self, m: Msg) -> Vec<Value> {
        match m {
            Msg::Line(line) => match serde_json::from_str::<Req>(&line) {
                Ok(r) => self.answer(&r).into_iter().collect(),
                Err(e) => vec![json!({ "ok": false, "error": e.to_string() })],
            },
            Msg::Engine(run, e) if run == self.run => vec![self.heard(e)],
            Msg::Ended(run) if run == self.run => vec![self.ended()],
            Msg::Waves(run, e) if run == self.reading => self.heard_waves(e),
            Msg::Learned(name, e) => vec![self.learned(name, e)],
            Msg::Saved(done) => self.saved(done),
            Msg::Tick => {
                self.save();
                self.ticks += 1;
                if let Some(o) = self.open.as_ref().filter(|_| self.ticks % 5 == 0) {
                    let (path, tx) = (o.recording.clone(), self.tx.clone());
                    thread::spawn(move || { let _ = tx.send(Msg::There(path.is_file())); });
                }
                Vec::new()
            }
            Msg::There(there) if there != self.there && self.open.is_some() => {
                self.there = there;
                let mut out = Out::new();
                out.insert("event".into(), json!("engine"));
                self.show(&mut out);
                vec![Value::Object(out)]
            }
            _ => Vec::new(),
        }
    }
}

/// UTF-16 units between two places, counted in characters, of a text in lines.
fn units_between(lines: &[String], from: usize, to: usize) -> usize {
    let (mut at, mut units) = (0, 0);
    for line in lines {
        let n = line.chars().count();
        if at > to { break }
        if at + n >= from { let (a, z) = (from.saturating_sub(at).min(n), (to - at).min(n)); units += line.chars().skip(a).take(z.saturating_sub(a)).map(char::len_utf16).sum::<usize>(); if to > at + n && from <= at + n { units += 1 } }
        at += n + 1;
    }
    units
}

/// The whole path, without the "\\?\" Windows puts before it, which other programs do not understand.
fn plain(path: &Path) -> PathBuf {
    let whole = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
    match whole.to_str().and_then(|s| s.strip_prefix(r"\\?\")) { Some(s) if !s.starts_with("UNC") => s.into(), Some(_) => path.into(), None => whole }
}

/// No black window for the engine on Windows, and the one who uses the computer comes first; elsewhere the engine sees to that itself.
#[cfg(windows)]
fn quiet(c: &mut Command) { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000 | 0x4000); }
#[cfg(not(windows))]
fn quiet(_: &mut Command) {}

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut app = App::new(tx.clone());
    let lines = tx.clone();
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) { if !line.trim().is_empty() && lines.send(Msg::Line(line)).is_err() { return } }
        let _ = lines.send(Msg::Eof);
    });
    thread::spawn(move || while tx.send(Msg::Tick).is_ok() { thread::sleep(Duration::from_secs(1)) });
    let rest = rx;
    while let Ok(m) = rest.recv() {
        // The app is gone, perhaps it crashed: what was typed is saved all the same.
        if matches!(m, Msg::Eof) {
            app.stop();
            app.stop_waves();
            // The save under way first: there may be more than it holds.
            while app.open.as_ref().is_some_and(|o| o.saver.under_way()) {
                match rest.recv() { Ok(Msg::Saved(done)) => { if let Some(o) = &mut app.open { o.saver.end(done); } } Ok(_) => {} Err(_) => break }
            }
            if let Some(o) = &mut app.open { if let Some(job) = o.saver.begin(&o.project) { o.saver.end(job.run()); } }
            return;
        }
        for said in app.take(m) {
            let mut out = std::io::stdout().lock();
            let _ = serde_json::to_writer(&mut out, &said);
            let _ = out.write_all(b"\n").and_then(|()| out.flush());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window that does only what it is told, and must end up with the text and margin the core has.
    struct Window { app: App, rx: mpsc::Receiver<Msg>, text: Vec<u16>, rows: Vec<Value>, state: Value, id: u64 }
    impl Window {
        fn new(dir: &Path) -> Window {
            let (tx, rx) = mpsc::channel();
            let mut w = Window { app: App::new(tx), rx, text: vec![], rows: vec![], state: Value::Null, id: 0 };
            w.ask(json!({ "cmd": "hello", "data_dir": dir.join("data"), "system": "en" }));
            w
        }
        fn see(&mut self, v: &Value) {
            if let Some(o) = v.get("opened") { self.text = o["text"].as_str().unwrap().encode_utf16().collect() }
            if let Some(c) = v.get("change") {
                let (at, removed) = (c["at"].as_u64().unwrap() as usize, c["removed"].as_u64().unwrap() as usize);
                self.text.splice(at..at + removed, c["text"].as_str().unwrap().encode_utf16());
            }
            if let Some(r) = v.get("rows") {
                let (from, removed) = (r["from"].as_u64().unwrap() as usize, r["removed"].as_u64().unwrap() as usize);
                self.rows.splice(from..from + removed, r["rows"].as_array().unwrap().iter().cloned());
            }
            if let Some(s) = v.get("state") { self.state = s.clone() }
        }
        fn ask(&mut self, mut r: Value) -> Value {
            self.id += 1;
            r["id"] = json!(self.id);
            for v in self.app.take(Msg::Line(r.to_string())) { self.see(&v); if v["id"] == json!(self.id) { return v } }
            // It comes later.
            loop { let m = self.rx.recv_timeout(Duration::from_secs(5)).unwrap(); for v in self.app.take(m) { self.see(&v); if v["id"] == json!(self.id) { return v } } }
        }
        fn right(&self) {
            let Some(o) = &self.app.open else { return };
            assert_eq!(String::from_utf16(&self.text).unwrap(), o.project.doc.text());
            assert_eq!(json!(self.rows), json!(self.app.rows()));
            assert_eq!(self.rows.len(), o.project.doc.turns.len());
        }
    }

    fn some(dir: &Path) -> PathBuf {
        let file = dir.join("a.srt");
        std::fs::write(&file, "1\n00:00:01,000 --> 00:00:03,000\nKARI: Hei 🐦 på deg\n\n2\n00:00:04,000 --> 00:00:05,000\nOLA: Ja 🎉🎉 da\n\n3\n00:00:09,000 --> 00:00:10,000\nKARI: hei igjen\n").unwrap();
        file
    }

    /// A window that does what "do" says: its text, what is selected, and its clipboard.
    struct Typist { w: Window, at: (usize, usize), clipboard: String, ran: Vec<String> }
    impl Typist {
        fn does(&mut self, v: Value) -> bool {
            for d in v["do"].as_array().cloned().unwrap_or_default() {
                let n = |i: usize| d[i].as_u64().unwrap() as usize;
                match d[0].as_str().unwrap() {
                    "select" => self.at = (n(1), n(2)),
                    "change" => { self.w.see(&json!({ "change": d[1] })); let c = d[1]["cursor"].as_u64().unwrap() as usize; self.at = (c, c) }
                    "copy" => self.clipboard = d[1].as_str().unwrap().into(),
                    "paste" => { let v = self.w.ask(json!({ "cmd": "paste", "text": self.clipboard, "on": d[1], "count": d[2], "from": self.at.0, "to": self.at.1 })); self.does(v); }
                    "run" => self.ran.push(d[1].as_str().unwrap().into()),
                    other => panic!("{other}"),
                }
            }
            if let Some(n) = self.w.ask(json!({ "cmd": "rest", "from": self.at.0, "to": self.at.1 }))["cursor"].as_u64() { self.at = (n as usize, n as usize) }
            v["taken"] == json!(true)
        }
        fn press(&mut self, key: &str, typed: &str) -> bool {
            let v = self.w.ask(json!({ "cmd": "press", "key": key, "typed": typed, "from": self.at.0, "to": self.at.1 }));
            self.does(v)
        }
        fn keys(&mut self, keys: &str) {
            for c in keys.chars() {
                let key = if c.is_uppercase() { format!("shift+{}", c.to_lowercase()) } else { c.to_string() };
                if self.press(&key, &c.to_string()) { continue }
                let v = self.w.ask(json!({ "cmd": "edit", "at": self.at.1, "removed": 0, "text": c }));
                self.at = (v["change"]["cursor"].as_u64().unwrap() as usize, v["change"]["cursor"].as_u64().unwrap() as usize);
            }
            self.w.right();
        }
        fn text(&self) -> String { String::from_utf16(&self.w.text).unwrap() }
    }

    #[test]
    fn the_keys_of_vim_and_emacs_work_through_the_service() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("talk.txt");
        std::fs::write(&file, "\u{1f600} one two\n\nthree four\n\nfive six\n\nseven eight\n").unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "settings", "keys": "vim" }));
        let map = w.ask(json!({ "cmd": "keymap" }));
        assert_eq!((&map["chosen"], &map["block"]), (&json!("vim"), &json!(true)));
        w.ask(json!({ "cmd": "open", "path": file }));
        let mut t = Typist { w, at: (0, 0), clipboard: String::new(), ran: vec![] };
        let whole = t.text();
        assert_eq!(whole, "\u{1f600} one two\nthree four\nfive six\nseven eight");
        // A letter of two units in front of it all.
        t.keys("wx");
        assert_eq!((t.text().lines().next().unwrap(), t.at.1, t.clipboard.as_str()), ("\u{1f600} ne two", 3, "o"));
        t.keys("ujddp");
        assert_eq!(t.text(), "\u{1f600} one two\nfive six\nthree four\nseven eight");
        t.keys("uu");
        assert_eq!(t.text(), whole, "each is one step");
        t.keys("ggwcwONE");
        assert!(t.press("escape", ""));
        t.keys("w.");
        assert_eq!(t.text().lines().next().unwrap(), "\u{1f600} ONE ONE");
        t.keys("G");
        assert_eq!(t.w.ask(json!({ "cmd": "go", "to": t.at.1, "from": t.at.1 }))["cursor"], json!(9), "back from the jump");
        t.keys(":");
        assert_eq!(t.ran, ["palette"]);
        t.w.ask(json!({ "cmd": "settings", "keys": "emacs" }));
        let map = t.w.ask(json!({ "cmd": "keymap" }));
        assert!(map["keys"].as_array().unwrap().contains(&json!(["ctrl+k", "delete-rest"])), "{map}");
        assert!(!t.press("x", "x"), "Emacs' keys are in the keymap");
        t.at = (3, 3);
        let v = t.w.ask(json!({ "cmd": "run", "text": "delete-rest", "from": 3, "to": 3 }));
        t.does(v);
        assert_eq!((t.text().lines().next().unwrap(), t.clipboard.as_str()), ("\u{1f600} ", "ONE ONE"));
        t.w.right();
    }

    #[test]
    fn the_window_has_the_text_the_core_has_whatever_is_done_to_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "open", "path": some(dir.path()) }));
        w.right();
        let mut seed = 7_u64;
        let mut dice = |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed as usize % n.max(1) };
        for i in 0..3000 {
            let end = w.text.len();
            // Never in the middle of a bird: no text view puts its cursor there.
            let mut place = |w: &Window| { let mut p = dice(end + 1); while p < end && (0xDC00..0xE000).contains(&w.text[p]) { p += 1 } p };
            let (a, z) = (place(&w), place(&w));
            let (a, z) = (a.min(z), a.max(z).min(a.min(z) + 9));
            let z = if z < end && (0xDC00..0xE000).contains(&w.text[z]) { z + 1 } else { z };
            let new = ["", "x", " ", "\n", "🐦", "to ord", "å\nø"][dice(7)];
            match dice(12) {
                11 => { let spot = dice(10); w.ask(json!({ "cmd": "put", "from": a, "to": z, "spot": spot })); }
                9 => { let style = ["bold", "italic", "yellow", "blue", ""][dice(5)]; w.ask(json!({ "cmd": "style", "from": a, "to": z, "text": style })); }
                10 => { w.ask(json!({ "cmd": "shift", "from": a, "to": z, "time": 0.1 })); }
                0 => { w.ask(json!({ "cmd": "undo" })); }
                1 => { w.ask(json!({ "cmd": "redo" })); }
                2 => { w.ask(json!({ "cmd": "speaker", "from": a, "to": z, "who": dice(3) })); }
                3 => { w.ask(json!({ "cmd": "replace", "text": "hei", "with": "🐦!", "only": null })); }
                4 => { w.ask(json!({ "cmd": "check", "at": a, "on": i % 2 == 0 })); }
                _ => { w.ask(json!({ "cmd": "edit", "at": a, "removed": z - a, "text": new })); }
            }
            w.right();
        }
    }

    #[test]
    fn places_are_counted_as_the_app_counts_them() {
        let dir = tempfile::tempdir().unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "open", "path": some(dir.path()) }));
        assert_eq!(w.ask(json!({ "cmd": "find", "text": "på" }))["places"], json!([[7, 2]]), "a bird is two");
        assert_eq!(w.ask(json!({ "cmd": "find", "text": "da" }))["places"], json!([[22, 2]]));
        let said = w.ask(json!({ "cmd": "said", "time": 4.9 }))["place"].clone();
        assert_eq!(said, json!([22, 2]));
        assert!(w.ask(json!({ "cmd": "time", "at": 22 }))["time"].as_f64().unwrap() > 4.5);
        assert_eq!(w.ask(json!({ "cmd": "quote", "from": 7, "to": 9 }))["text"], json!("«på» (KARI, 0:01)"));
        w.ask(json!({ "cmd": "rename", "who": 0, "text": "Kari" }));
        assert_eq!(w.rows[0]["name"], json!("Kari"));
        assert_eq!(w.state["speakers"], json!(["Kari", "OLA"]));
        // Two of them as one: the other keeps its number, and is nobody.
        w.ask(json!({ "cmd": "rename", "who": 1, "text": "Kari" }));
        assert_eq!(w.state["speakers"], json!(["Kari", null]));
        w.ask(json!({ "cmd": "undo" }));
        assert_eq!(w.state["speakers"], json!(["Kari", "OLA"]));
        let time = w.ask(json!({ "cmd": "find", "text": "0:04" }));
        assert_eq!((&time["time"], &time["places"]), (&json!(4.0), &json!([[14, 2]])));
        let both = w.ask(json!({ "cmd": "find", "text": "på", "also": ["da"] }));
        assert_eq!(both["places"], json!([[7, 2], [22, 2]]));
        assert_eq!(w.ask(json!({ "cmd": "replace", "text": "på", "also": ["da"], "with": "x" }))["count"], json!(2));
    }

    #[test]
    fn styles_and_keys_are_there_for_every_app() {
        let dir = tempfile::tempdir().unwrap();
        let mut w = Window::new(dir.path());
        let ids = |v: &Value| v["actions"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(w.ask(json!({ "cmd": "open", "path": dir.path().join("talk.pdf") }))["ok"], json!(false), "it is not a recording either");
        assert!(!ids(&w.ask(json!({ "cmd": "actions" }))).contains(&"bold".into()), "nothing is open to be bold");
        assert!(ids(&w.ask(json!({ "cmd": "actions", "all": true }))).contains(&"bold".into()), "the list of keys has them all");
        w.ask(json!({ "cmd": "open", "path": some(dir.path()) }));
        // "på" comes after the bird, which is two.
        w.ask(json!({ "cmd": "style", "from": 7, "to": 9, "text": "bold" }));
        assert_eq!(w.rows[0]["looks"], json!([[7, 2, "bold"]]));
        w.ask(json!({ "cmd": "style", "from": 7, "to": 9, "text": "bold" }));
        assert_eq!(w.rows[0]["looks"], json!([]));
        assert_eq!(w.ask(json!({ "cmd": "style", "from": 7, "to": 9, "text": "loud" }))["ok"], json!(false));
        w.ask(json!({ "cmd": "put", "from": 7, "to": 7, "spot": 8 }));
        assert_eq!((&w.rows[0]["spot"], &w.rows[1]["spot"]), (&json!(8), &json!(0)));
        let on = w.ask(json!({ "cmd": "subtitle", "time": 1.5 }))["subtitle"].clone();
        assert_eq!((&on["lines"], &on["spot"]), (&json!("Hei 🐦 på deg"), &json!(8)));
        assert_eq!(w.ask(json!({ "cmd": "subtitle", "time": 7.0 }))["subtitle"], Value::Null);
        w.ask(json!({ "cmd": "dress", "dress": { "font": "serif", "size": 90, "apart": 175 } }));
        assert_eq!(w.state["dress"], json!({ "font": "serif", "size": 32, "apart": 175 }));
        let found = w.ask(json!({ "cmd": "actions", "text": "kari", "names": { "speaker-1": "Give this to KARI", "speaker-2": null } }));
        assert_eq!(found["actions"][0], json!({ "id": "speaker-1", "name": "Give this to KARI", "key": "Ctrl 1" }));
        std::fs::write(dir.path().join("data").join(keys::FILE), r#"[{ "key": "ctrl+k b", "command": "bold" }, { "key": "ctrl+q", "command": "no-such-thing" }]"#).unwrap();
        let map = w.ask(json!({ "cmd": "keymap" }));
        assert!(map["keys"].as_array().unwrap().contains(&json!(["ctrl+k b", "bold"])), "{map}");
        assert!(map["toast"].as_str().unwrap().contains("no-such-thing"), "{map}");
    }

    #[test]
    fn closing_waits_until_all_is_saved_and_opening_again_is_where_one_was() {
        let dir = tempfile::tempdir().unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "open", "path": some(dir.path()) }));
        w.ask(json!({ "cmd": "edit", "at": 0, "removed": 3, "text": "Hallo" }));
        w.ask(json!({ "cmd": "place", "at": 6, "time": 2.5 }));
        assert_eq!(w.ask(json!({ "cmd": "close" }))["ok"], json!(true));
        let mut w = Window::new(dir.path());
        let again = w.ask(json!({ "cmd": "open", "path": dir.path().join("a.ravn") }));
        assert!(again["opened"]["text"].as_str().unwrap().starts_with("Hallo 🐦"));
        assert_eq!((&again["opened"]["cursor"], &again["opened"]["time"]), (&json!(6), &json!(2.5)));
        // The subtitles opened once more do not go over what was corrected.
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "open", "path": dir.path().join("a.srt") }));
        assert_eq!(w.state["title"], json!("a (2)"));
    }

    #[test]
    fn a_folder_that_is_gone_keeps_the_window_open_until_the_user_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let there = dir.path().join("there");
        std::fs::create_dir(&there).unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "open", "path": some(&there) }));
        w.ask(json!({ "cmd": "edit", "at": 0, "removed": 0, "text": "x" }));
        std::fs::remove_dir_all(&there).unwrap();
        let no = w.ask(json!({ "cmd": "close" }));
        assert_eq!(no["ok"], json!(false));
        assert!(w.app.open.is_some());
        assert_eq!(w.ask(json!({ "cmd": "close", "lose": true }))["ok"], json!(true));
    }

    #[cfg(unix)]
    #[test]
    fn a_new_recording_is_asked_about_and_then_written_down() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let (sound, engine, models) = (dir.path().join("b.mp3"), dir.path().join("engine"), dir.path().join("models"));
        std::fs::write(&sound, "sound").unwrap();
        // A pretend engine; and pretend models, which have only to be as long as the real ones.
        std::fs::write(&engine, "#!/bin/sh\nif [ \"$1\" = --waves ]; then echo '{\"kind\":\"waves\",\"at\":0,\"letters\":\"00OO\"}'; exit; fi\necho '{\"kind\":\"opened\",\"duration\":9.0}'\necho '{\"kind\":\"turn\",\"heard\":2.0,\"turn\":{\"speaker\":0,\"text\":\"Hei du\",\"words\":[[0,3,0.5,1.0,0.9],[4,2,1.0,2.0,0.2]],\"start\":0.5,\"end\":2.0,\"lang\":\"en\"}}'\necho '{\"kind\":\"done\"}'\n").unwrap();
        std::fs::set_permissions(&engine, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "hello", "data_dir": dir.path().join("data"), "engine": engine, "models": models }));
        assert_eq!(w.ask(json!({ "cmd": "open", "path": sound }))["ask"]["name"], json!("b.mp3"));
        let asks = w.ask(json!({ "cmd": "begin", "path": sound, "languages": ["en"], "people": 0 }));
        assert_eq!(asks["download"]["size"], json!("707 MB"), "nothing is fetched before the user says yes");
        for f in models::needed(&["en".into()]) { let p = models.join(f.path); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::File::create(p).unwrap().set_len(f.size).unwrap(); }
        w.ask(json!({ "cmd": "listen" }));
        while w.state["progress"] != Value::Null { let m = w.rx.recv_timeout(Duration::from_secs(5)).unwrap(); for v in w.app.take(m) { w.see(&v) } }
        w.right();
        assert_eq!(String::from_utf16(&w.text).unwrap(), "Hei du");
        assert_eq!((&w.rows[0]["name"], &w.rows[0]["doubts"]), (&json!("Speaker 1"), &json!([[4, 2]])));
        assert_eq!(w.state["banner"], Value::Null);
        // The sound as waves, and once more when all of it is known.
        w.ask(json!({ "cmd": "waves" }));
        let mut said = Vec::new();
        while said.last().is_none_or(|v: &Value| v["done"] != json!(true)) { let m = w.rx.recv_timeout(Duration::from_secs(5)).unwrap(); said.extend(w.app.take(m).into_iter().filter(|v| v["event"] == "waves")) }
        assert_eq!((said.len(), &said[1]["heights"]), (2, &json!("00OO")));

        // A text written by hand, without times: they are found, and no letter is changed.
        std::fs::write(dir.path().join("b.txt"), "Hei, du!").unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({ "cmd": "hello", "data_dir": dir.path().join("data"), "engine": engine, "models": models }));
        w.ask(json!({ "cmd": "open", "path": dir.path().join("b.txt") }));
        assert_eq!(w.state["banner"]["does"], json!("fit"));
        assert_eq!(w.ask(json!({ "cmd": "fit" }))["ask"]["name"], json!("b.mp3"));
        w.ask(json!({ "cmd": "fit", "languages": ["en"] }));
        while w.state["progress"] != Value::Null { let m = w.rx.recv_timeout(Duration::from_secs(5)).unwrap(); for v in w.app.take(m) { w.see(&v) } }
        w.right();
        assert_eq!((String::from_utf16(&w.text).unwrap().as_str(), &w.rows[0]["start"], &w.state["banner"]), ("Hei, du!", &json!(0.5), &Value::Null));
    }

    #[test]
    fn two_windows_with_one_new_recording_lose_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let sound = dir.path().join("b.mp3"); std::fs::write(&sound, "x").unwrap();
        let (mut one, mut two) = (Window::new(dir.path()), Window::new(dir.path()));
        assert!(one.ask(json!({"cmd":"open","path":sound}))["ask"].is_object());
        assert!(two.ask(json!({"cmd":"open","path":sound}))["ask"].is_object());
        one.ask(json!({"cmd":"begin","path":sound,"languages":["en"],"people":0}));
        one.ask(json!({"cmd":"edit","at":0,"removed":0,"text":"An hour of corrections"}));
        assert_eq!(one.ask(json!({"cmd":"close"}))["ok"], json!(true));
        two.ask(json!({"cmd":"begin","path":sound,"languages":["en"],"people":0}));
        assert_eq!(two.ask(json!({"cmd":"close"}))["ok"], json!(true));
        assert_eq!(Project::load(&dir.path().join("b.ravn")).unwrap().doc.text(), "An hour of corrections");
    }
    #[test]
    fn a_window_nobody_typed_in_leaves_no_old_copy() {
        let dir = tempfile::tempdir().unwrap();
        let mut w = Window::new(dir.path());
        w.ask(json!({"cmd":"open","path":some(dir.path())}));
        w.ask(json!({"cmd":"close"}));
        let f = dir.path().join("a.ravn");
        let (mut one, mut two) = (Window::new(dir.path()), Window::new(dir.path()));
        one.ask(json!({"cmd":"open","path":f})); two.ask(json!({"cmd":"open","path":f}));
        one.ask(json!({"cmd":"edit","at":0,"removed":0,"text":"CORRECTED "}));
        one.ask(json!({"cmd":"close"}));
        two.ask(json!({"cmd":"close"}));
        assert!(!dir.path().join("a (2).ravn").exists());
    }
}
