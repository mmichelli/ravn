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
| Ctrl+- / Ctrl+= with Alt | slower, faster (0.5 to 2, same pitch) |
| Ctrl+↑ / Ctrl+↓ | the turn before, the turn after |
| F8 | the next word the model was unsure of |
| Ctrl+1 … 9 | this turn, or the turns selected, belongs to speaker 1 … 9 |
| Ctrl+Enter | checked up to here |

The word being said is marked. The view follows it only until the user types, scrolls or clicks, and
again when they press play.

### Speech

Parakeet v3 gives word times and confidences by itself, about 11 times faster than the speech on this
computer. Norwegian goes to NB-Whisper, exported again with the attention its word times are worked out from.
Speakers are told apart over the whole recording, not live as in Elg.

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

Two more are tested, not modelled: the recording is never written to, and nothing connects unasked.

## How we know it is done

The acceptance tests in [jobs.md](../../product/jobs.md). Those a program can run are in the test suite. Those
that need NVivo, MAXQDA, a stopwatch or a Mac on a desk are listed as not done until they are.
