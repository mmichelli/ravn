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
rewrites what was said. Voice profiles across recordings. Pseudonyms (later, perhaps).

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

The word being said is marked. The view follows it only until the user types, scrolls or clicks, and
again when they press play. When the word is out of sight, "Back to the sound" is offered.

### Sound waves

Two strips below the text, both drawn from the same outline of the sound (its loudest point in each fiftieth of a second):

- **Close by**: some 20 seconds with the playhead in the middle, moving under it as it plays. The waves have the colour of
  whoever is speaking, so a change of speaker is seen before it is heard, and sound that nobody has written down is grey.
  The word being said is shaded. Click to go there, drag to pull the sound along, scroll to see more or less of it.
- **The whole recording**, in place of a plain slider: what has been played is coloured. It is still a slider to the
  keyboard and to a screen reader.

The outline comes from the engine (`--waves`), a minute at a time, so it fills in while the user is already working. It is
worked out anew each time and never written to disk: it is made of the recording, and would have to be deleted with it.
Heights are relative to how loud this recording is, so a quiet one is as readable as a loud one. Without a recording
there are no strips.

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

**Voices and people are two things.** The engine numbers the voices it hears; the user names, adds and
merges people. A voice belongs to a person from the first time it is heard, and when the user says that two
are the same, what is heard of either later is that person's.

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
  capitals, or has a time beside it.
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
