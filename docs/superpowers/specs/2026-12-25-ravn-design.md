# Ravn: design

Date: 2026-12-25
Status: approved to build without further sign-off (the user, 2026-12-25)

## Why

Swiftner is gone, and its Studio with it. What was worth keeping was one job: getting
from a long recording to a text somebody can vouch for. Ravn does that job and only that,
as a native app on the user's own computer, in the family of Elg and Ekorn.

The [jobs research](../../product/jobs.md) says where the time goes: about two hours of
correcting for each hour of speech. So Ravn is an editor first, and a transcriber second.

## Goals, by job

1. **Correct a long recording.** Type without waiting anywhere in ten hours of transcript. The
   sound follows the text and the text follows the sound. Correcting a word does not stop the sound.
   Everything can be done from the keyboard.
2. **Names, terms and speakers.** Fix a name everywhere in one step; rename, split and merge speakers.
3. **Confidential.** Nothing leaves the computer. One download, when the user asks for it.
4. **Carry on another day.** Nothing typed is lost. Ravn opens where the user was, and knows how
   far they have checked.
5. **Hand it on.** Word, plain text, SRT and VTT, laid out for the program they are going to.

## Non-goals

Recording. Editing video or sound. Sharing, accounts, a server. Summaries, or any language model that
rewrites what was said. Pseudonyms (later, perhaps).

## Anti-goals

- A window that waits: for the disk, for the engine, for a layout of the whole text.
- Text that looks checked and is not. Ravn never says a word is right, only that it was unsure.
- "GDPR compliant" or "approved by Sikt" on the website. Local is not the same as approved.
- Anything the user typed being changed by the engine.

## Approaches

1. **A Rust core, the Linux window first, then Mac and Windows** (chosen by the user). The editor is
   got right once. Costs some engine code shared with Elg by copying.
2. All three windows from the start. Every change to the editor three times while it still moves.
3. One interface drawn in Rust for all three. Text input and accessibility would be ours to build.

## Parts

    recording ─▶ ravn-engine (own process) ─▶ JSON lines ─▶ ravn-core (Project, Doc) ─▶ window
                                                              │
                                                              └─▶ interview.ravn beside the recording

- `crates/core`: the transcript, editing, undo, find, exports, the project file. No screen, no network.
- `crates/engine`: decodes the file, tells speakers apart, transcribes with word times. The only part
  with C++ in it, in a process of its own: when it dies, the text does not.
- `crates/gtk`: the Linux window. `crates/service`, `apps/mac`, `apps/windows`: the other two.

### The text

A turn is a line in one text view. Its speaker and time stand in the margin, outside the text, so they
cannot be typed into. Every word has a start, an end and how sure the model was. **A word nobody touched
keeps its time**, and new words share the time of what they replaced. The core owns undo, so that
renaming a speaker and typing a letter are undone in the same way.

### Playing

| Key | Does |
|---|---|
| Tab, or Ctrl+Space | play and stop; stopping steps back 1.5 s (can be set, also to nothing) |
| Click in the text | the recording goes to the start of that sentence; it plays on if it played, and stays stopped if it did not |
| Ctrl+click on a word, Ctrl+J | play from that word |
| Alt+← / Alt+→ | five seconds back or on |
| Alt+− / Alt++ | slower, faster (0.5 to 2, same pitch) |
| Ctrl+↑ / Ctrl+↓ | the turn before, the turn after |
| F7 | on from where the checking stopped |
| F8 / Shift+F8 | the next word the model was unsure of, the one before |
| Ctrl+1 … 9 | this turn, or the turns selected, belongs to speaker 1 … 9 |
| Ctrl+Enter / Ctrl+Shift+Enter | checked up to here, not checked from here on |
| Ctrl+F / Ctrl+H | find, find and replace |
| Ctrl+Shift+C | copy as a quote, with who said it and when |
| Ctrl+Shift+P | all actions, found by typing |
| Ctrl+T | timing: move the times, or tie them to the recording |
| F9 | show or hide the video |

The word being said is marked. The view follows it only until the user types or scrolls, and
again when they press play or click in the text. Selecting with the mouse moves nothing. Those who click only to correct can
turn the going off in the settings. A click never makes the text move under the pointer. When the word is out of sight, "Back to the sound" is offered.

On Linux the recording is played by GStreamer, and nearly every recording needs two of its plug-ins: good (WAV, MP3, FLAC, MP4, and speed
at the same pitch) and libav (AAC, as phones and video meetings record it). A new Ubuntu 24.04 desktop has the first and not the second; a
new Arch or Omarchy may have neither. The text is written all the same, since the engine reads the recording itself. A recording that cannot
be played is said so when it is opened and each time play is pressed, and the play button stays as it is. When a plug-in is why, the
message names it and stays until it is closed, and the installer gives the command for the computer's own package manager.

### Video

A recording with a picture shows it: to the right of the text, above it when the window is narrower than 900. A click on it plays
and stops. It is made small (at most 854 × 480) before it reaches the window, frames that come too late are dropped, and a hidden
picture is not decoded at all, so that an old machine loses nothing by it. When the picture cannot be shown, the sound still plays.

### Timing

For a text whose times do not match: subtitles made for another cut, the sound from a recorder and the picture from a camera.
A card above the bar (Ctrl+T), not a dialog, because one must play and click while it is open.

- **Move** the times by 0.1 or 1 second, earlier or later: all of them, or the turns selected. Turns selected stop at their neighbours.
- **Sync.** Stop where a word is heard, click the word, press the button. The first such point moves everything. One more, at
  least a minute away, holds the first where it is and stretches what lies between and beyond: that is what drift needs. A new point near
  an old one takes its place. Two points that would change the speed by more than a quarter are refused. The points are kept in the file.
- **Auto-sync**: Ravn listens and gives each word its time, as for a text without times. Also right when something is cut out in the middle.
- While the card is open a click does not move the recording, and stopping does not step back: "now" must stay now.
- **Another recording** can be chosen for the text; then the card opens by itself.

It changes no letter. It can be undone like anything else; pressing the same button again and again is one step. How far it is checked
follows the turns and not the clock. What falls before the start of the recording keeps its place in the text, reads 0:00, and is left out of
subtitles. Times are moved only when all is written down: until then they are the recording's own.

### Subtitles on the picture

The video shows the subtitle of what is being said, cut as the subtitle files will cut it, so that what is seen is what is exported. Shift+F9
shows or hides it.

- **Placement**: a subtitle is dragged to where it should be and stops at one of nine places: three across, three down. The turn it belongs to keeps
  the place, and all of the turns selected when it is one of them. By keyboard: Alt+Shift+arrows, one step at a time.
- Nine and not anywhere, because those are the places every subtitle file has a way of saying: `{\\an1}`–`{\\an9}` in SRT, `line`, `position` and `align` in VTT.
  Nothing is written for the usual place, below in the middle. Both are read back when subtitles are imported, and a new place begins a new turn.
- It is a change like any other: undone with Ctrl+Z, kept in the file, and both halves have it when a turn is split.

### Styling

- **A turn, or what is selected**: bold, italic, underlined, or marked in one of three colours (Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+Shift+H). Without a
  selection it is the word at the cursor (three clicks select a turn). The same again takes it away. It is a change like any other: undone with Ctrl+Z, kept in the file, and it stays
  on its letters when the text around it is edited, split or joined. What replaces styled letters in one go is styled as they were.
- **The whole transcript**: the font (Sans, Serif or Mono), the size (Ctrl++, Ctrl+−, Ctrl+0) and how far apart the lines are.
  Kept with the transcript, and the next new one begins like the last.
- **Exports**: Word, NVivo and MAXQDA files get the styles, and the Word file the font, size and spacing. Markdown gets `**`, `*`, `<u>` and `==`.
  Subtitles get bold, italic and underline, which players know, and no colours. Plain text gets none.
- Styling never counts as correcting: a doubtful word stays doubtful.

### Actions

Everything Ravn can do is one list in the core (`keys.rs`), as in Elg and as in VS Code: a name, an id and its keys. The menu, the tips, the list
of keys and the palette (Ctrl+Shift+P) are made from it. Type in the palette to find an action by any part of its name, in the user's language or in English;
Enter does it. It shows only what can be done now, and the people in this transcript by name.

The keys can be changed in `keymap.json`, written as in VS Code (`{ "key": "ctrl+k ctrl+t", "command": "timing" }`, `-` before a command lets go of
its key). It is read again when it is saved. A wrong line is skipped and told about; the rest works. A letter alone is for typing and cannot be a key.

Ctrl is Cmd on a Mac. Where a Mac has another use for the key, Ravn takes another one: Cmd+Space and Cmd+H are the system's, and Option with the
arrows moves by word in every text, so playing, finding and replacing, five seconds back or on, and moving a subtitle are on Option+Cmd there.

### Editing with the keys

The keys are VS Code's, Vim's or Emacs' (Settings, or "Vim keys" and so on in the palette, which is also the way out for somebody who
came into Vim by accident). `keymap.json` is on top of whichever is chosen.

- **The core decides, the window does.** `hands.rs` gets the key, the text and what is selected, and answers with what to do: select this,
  replace that, run a command. So the three apps have the same Vim, and it is tested without a screen.
- A line in Vim and Emacs is a **turn**, as it is in the file. `gj`, `gk` and the arrows go by the rows on the screen.
- **What is left of a turn keeps its speaker.** A turn deleted whole takes nothing with it: the next one keeps its speaker and its times, and so it
  does when what went was empty, or was all of one turn and the beginning of the next. Two turns that both have words left are one, and the first one's.
- **A turn that is moved keeps its speaker**, for nobody else said it. Put back where it was said, with `p` or paste, it has its times again too;
  put anywhere else it gets the times between its neighbours, as anything typed does. A copy has the speaker of the turn it is put beside.
- **A change that is as many turns as what it takes the place of** is made turn by turn: each keeps its speaker. And as many words as there were
  have the times of those, one by one.
- **Changing between small and capital letters, and making turns one, says nothing about the words**: times, styles and doubts stay.
  Only when it is one word has somebody looked at it, and it is in doubt no longer.
- **Vim**: normal, insert, visual and visual line; counts; `d c y gu gU g~` with every movement and with words, sentences, turns, quotes and
  brackets; `. u Ctrl+R p P J r x s ~ f t ; , * n N / zz`. All that was typed between going into insert and Escape is one step to undo;
  going somewhere else in between, with an arrow or a click, begins a new one, and `.` types what was typed after it. A movement that ends where a turn
  begins stops at the end of the one before, so that `d)` and `db` never make two turns one; from a turn's beginning it takes whole turns. `*` finds whole words.
  `:` opens the palette, since there is nothing to save or quit. No macros, marks or named registers. The cursor is a block except in insert.
- **Emacs**: movement, the mark, killing and yanking with `Alt+Y`, and `Ctrl+X` and `Ctrl+C` in front of the app's own commands. With the mark set,
  every movement selects from it, the arrows too; Home and End go to the turn's then. Typing, yanking, `Ctrl+D`, `Alt+D` and changing the case are done at the cursor and leave what is selected
  alone; Backspace, Delete and `Ctrl+W` take it out. The mark is gone when the text changes, or when the cursor goes somewhere by a click.
  What was selected with the mouse or with Shift is replaced by typing, as everywhere.
- Typing over what is selected is one step to undo, in all three.
- What is deleted or copied is on the clipboard, in all three, and what another program copied is what is pasted.
- Keys that would mean something else in the chosen set are not the app's: there the app's command has another key, and the tips say which.

**At the edges of the text** nothing is lost, nothing beeps, and the cursor is where the eye expects it:

| Where | VS Code, Emacs, and Vim while typing | Vim's normal mode |
|---|---|---|
| Up and Down | to the row above or below **on the screen**: from a turn's first row to the last row of the turn before, and the other way | the same with the arrows; `j` and `k` go by turns |
| A shorter row on the way | is stopped at its end; the row after has the column again | the same; `j` and `k` after `$` go to the end of each turn |
| Up on the first row, Down on the last | to the start of the text, or the end | stays |
| Left at a turn's start, Right at its end | to the end of the turn before, or the start of the next | stays |
| Home and End | the row's, on the screen; in Emacs `Ctrl+A` and `Ctrl+E` the turn's | the turn's, as `0` and `$` |
| A word back at a turn's start, a word on at its end | into the turn before, or the next | the same |
| Backspace at a turn's start, Delete at its end | the two turns are one, with a space between | `X` and `x` stay within the turn; `J` makes them one |
| Backspace at the start of the text, Delete at its end | nothing, and no step to undo | the same |
| The cursor at a turn's end | after the last letter | on the last letter; in an empty turn it is a line, for there is no letter to be on |

The cursor never comes to rest behind the player or the find bar, at either edge of the window.

**Back and forward** (Ctrl+Alt+−, Ctrl+Shift+−, a mouse's side buttons, `Ctrl+O` and `Ctrl+I` in Vim): to where one was in the text before a jump: a click, a match, a
doubtful word, the end. A jump is more than one turn away. The places move with the text when it is edited.

### Sound waves

One small strip in the player, between the time and the length: some 20 seconds with the playhead in the middle, moving under
it as it plays. It is there to show the pauses and to get back to a moment by hand, and it keeps quiet: the bars are grey, and only the
word being said has the accent. Click to go there, drag to pull the sound along, scroll to see more or less of it.

The whole recording is a plain slider, a thin line along the top of the player. (Tried and dropped: a strip from edge to edge in the
speakers' colours, and the whole recording as waves. They took the eye from the text.)

The outline comes from the engine (`--waves`), a minute at a time, so it fills in while the user is already working. It is
worked out anew each time and never written to disk: it is made of the recording, and would have to be deleted with it.
Heights are relative to how loud this recording is, so a quiet one is as readable as a loud one. Without a recording
there is no strip.

### Finding

What is looked for is found whatever its case. Other spellings of the same name in the text
(Isachsen, Isaksn) are offered beside it, and can be replaced together, as one step to undo. A time
(1:09) goes to the first word that begins within that second, as times are written without fractions.

### Speech

Parakeet v3 gives word times and confidences by itself, about 11 times faster than the speech on this
computer. Norwegian goes to NB-Whisper, exported again with the attention its word times are worked out from.
Speakers are told apart over the whole recording, not live as in Elg.

- NB-Whisper gives no confidences, so Norwegian has no doubtful words to go to, and Ravn says so.
- It hears at most 8 seconds at a time: longer, and it left words out. Speech that gave no text is
  listened to again, and where that fails too the text says `[…]` rather than nothing.
- One or two words of a sentence that the speaker model gave to somebody else stay with their sentence.

**Ten hours.** A recording of ten hours is an ordinary one. The engine never holds more of it than a part:

- It reads, tells voices apart in, and writes down one part at a time: the first 5 minutes, then 10 minutes at a time. Each part ends in
  the quietest place near its end, so that no word is cut. The first words are on the screen after minutes, not after hours, and memory
  does not grow with the length. (All at once took 3.8 GB for four hours, and grew with the square of the length.)
- The voices of a part are matched with those of the parts before by their signatures, in memory only. A voice that is like none of them
  is somebody new. When the user has said how many people there are, there are never more.
- Going on after a stop, the engine is told which stretches belong to which voice so far (`--so-far`), as the user has put them right,
  and makes the signatures again from the sound. They are not kept in between.
- The window works the same way: only what is in sight is laid out, marked and drawn, whatever the length.

**An ordinary machine is an old one**: four slow cores and 8 GB, with a browser open. Everything is measured held to two cores. What must
hold there for ten hours: the engine under 1.5 GB if the models allow it, and the rest of the computer usable while it works; the window
under 500 MB; a letter on the screen within 50 ms, with the find bar open too; opened in two seconds; saving never waited for.

What has been measured so far, on a fast computer:

| | Measured | Not known |
|---|---|---|
| The engine's memory, ten hours of English | 1,137 MB at most; after the fix below 1,257 MB for the first hour and 1,284 MB for another 16 minutes, all with four threads, as on a computer with up to eight cores. With six threads, as on a bigger one, 1,717 MB | both languages in one part: about 1.7 GB, which is over the limit |
| Ten hours of English, four threads | 67 minutes, the first words after 19 seconds | repeated after the fix; an old computer: estimated 3 to 4 hours, and 9 to 15 for Norwegian, from one short call |
| Words | 8,882 of 8,937 in the first hour, once a faint hiss keeps the speech finder from taking an MP3's silence for the end of the talk; without it a fifth of the ten hours was missing | a real meeting; long Norwegian |
| Killed halfway and gone on with | 16 minutes: the same seven people under the same numbers, 2,481 words against 2,489, no stretch missing | killed by the system for want of memory, rather than by hand |
| Who said it | 90 to 93 % of the time given to the right one, in made-up hours of 7 and 8 people | real voices in one room |
| The window, ten hours of text | 160 MB; a letter in 8 to 38 ms held to two cores, Vim's cursor being 5 of them | an old computer |

**Voices and people are two things.** The engine numbers the voices it hears; the user names, adds and
merges people. A voice belongs to a person from the first time it is heard, and when the user says that two
are the same, what is heard of either later is that person's.

**Voices Ravn knows.** A person who has been named can be known again in later recordings.

- *Only when asked.* Under a person's name is "Know this voice next time". It is off for everybody until the user turns it on: a voice's
  signature identifies a person, and some of those recorded have not agreed to that.
- *Learned from what the user has put right.* The engine makes the signature (`--voice`) from the turns that belong to the person when it is
  turned on, up to 30 seconds of the longest ones. Less than 5 seconds of speech is too little, and Ravn says so.
- *Kept in one place.* `voices.json` in Ravn's own folder: a name and a list of numbers, not sound. Never in the transcript, which is passed
  on to others, never in an export, and never sent anywhere. Signatures made while listening are compared and thrown away.
- *Compared once for each voice*, when the voices have been told apart and before the first word. A voice gets a name only when it is like
  enough and clearly liker than to anybody else known; and each name goes to one voice, the one most like it. If in doubt it is
  "Speaker 2": a wrong name is worse than none.
- *A name the user has given is never changed by it*, also when listening goes on after a stop.
- *Forgotten as easily.* The same switch, or the list in Settings.

The limits are 0.6 alike, and 0.1 more than to anybody else known. Measured on 40 people who read aloud in English on two or more
occasions (LibriSpeech dev-clean, 57 tries, 40 known at once): 54 got their name, none a wrong one, and none of 57 strangers got a name.
With 6 seconds of speech 53, over a telephone band 46, still with no wrong names. Not measured: interviews, Norwegian, siblings, a cold.

**Times that are only guesses** (a text from elsewhere, before it is fitted) are never shown, quoted or exported. An export that is no use
without times says so.

### The models

Nothing is downloaded before the user has seen how much, from where, and said yes. The files are checked
against checksums written into Ravn, a broken download goes on where it was, and Elg's models are
used where they are the same. Looking for them on this computer is a step of its own, which never connects.

### Files

- `interview.ravn` is written beside the recording. The recording is only read.
- An earlier version is kept each hour of work, the 40 last ones, in Ravn's own folder. The settings say where, and
  that deleting a transcript does not delete them: it matters to somebody who has promised to delete.

### Import

A transcript somebody has already made can be opened like a recording: subtitles (SRT, VTT), Word (.docx), plain text,
Markdown, and Whisper's JSON. The file is left as it was; the transcript is saved as a `.ravn` beside it, and the
recording of the same name is taken along when it is there.

- What Ravn exports, Ravn reads, with the same people, words and order.
- Names and times are found where they are usually written: `Kari: …`, `[00:01:02] Kari: …`, `Kari 0:03` on a line of its own
  (Teams, Otter), `… #00:01:02-3#` after a turn (f4, MAXQDA), a table with a column for each.
- Better a name left in the text than a sentence cut in two: something before a colon is a name only when it comes back, is in
  capitals, or has a time beside it. Once somebody has spoken, and nearly every paragraph begins with a name, one that
  comes once is a name too: there are people who say one thing.
- **A text without times gets them from the recording.** Ravn listens, compares what it hears with what is written, and gives
  each word the time it was said. It changes no letter of the text. When too little fits, it says that the two do not
  seem to belong together, and leaves the text alone. It asks first, as it takes as long as transcribing.

### Exports

The export asks where the text is going: Word, NVivo, MAXQDA, ATLAS.ti, subtitles, or a plain file.
Until somebody has imported one in the real program, the website says "laid out for".

## Promises

`spec/Ravn.tla` states what must hold whatever goes wrong, and TLC checks it. A change to a rule changes
the spec first. In words:

1. **Yours stays yours.** The engine only adds after what it has heard; it never changes a word.
2. **No gap, no echo.** An interrupted transcription goes on where it was.
3. **Never backwards.** An older version never takes the place of a newer one on disk.
4. **A failed save loses nothing.** The last good file is left as it was, the user is told, and it is tried again.
5. **Theirs stays theirs.** A file another program changed is not written over; ours goes beside it.
6. **Saved in the end.** Once the disk takes writes, what was typed is on it.

Tested, not modelled: the recording is never written to; what the user has said about people holds for what is
heard later; every edit leaves the window and the core with the same text. That nothing connects unasked was
checked by logging every connection while a recording was transcribed, on Linux.

## How we know it is done

The acceptance tests in [jobs.md](../../product/jobs.md). Those a program can run are in the test suite. Those
that need NVivo, MAXQDA, a stopwatch or a Mac on a desk are listed as not done until they are.
