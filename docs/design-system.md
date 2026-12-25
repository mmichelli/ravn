# Ravn's design system

One look for the website and the three apps. Ravn is a place to listen closely for hours: the text is the
picture, and everything else keeps still. It is family with [Elg](https://elg.michelli.no): the same type and the same shapes,
other colours. The website's tokens live in `site/style.css`; the apps' in `crates/gtk/src/colours.rs` and `style.css`,
`apps/mac/Sources/Ravn/Theme.swift` and `apps/windows/Theme.cs`. A value is changed here first, and then in all of them.

## Principles

1. **The text comes first.** Nothing moves it, covers it or recolours it but what the user does and the word being said.
2. **Colour means something.** Heather is Ravn: what is playing, and the one thing to press. The colours of people are only for people. Amber is only
   for what is looked for and for doubt. Grey is for what nobody has said anything about yet.
3. **The same thing looks the same** in the margin and in the lists: Kari is blue in both.
4. **A thing is said once,** where it is of use, in plain words. A button that explains itself has no line beside it.
5. **Everything has a key,** and its tip says which.

## Colour

| Token | Light | Dark | For |
|---|---|---|---|
| ground | `#F5F5F2` | `#14121C` | the window, behind the text and the player |
| page | `#FFFFFF` | `#1D1A28` | cards on the website |
| raised | `#FFFFFF` | `#292536` | menus, and the lists and fields in a dialog; the dialog itself has the ground's colour |
| ink | `#1E1A2B` | `#F0EEF5` | text, the playhead |
| muted | ink at 62 % | ink at 62 % | times, notes, what is secondary |
| quiet | ink at 38 % | ink at 38 % | the waves, and what is still to be played |
| accent (heather) | `#8A3F74` | `#E0A3CC` | play, the main button, what has been played, focus |
| said | accent at 18 % | accent at 30 % | behind the word being said |
| match / match now | `#E0AA3C` at 38 % / `#E0961E` at 80 % | at 34 % / 70 % | what is looked for / the one gone to |
| marks | yellow `#FAD63C` at 50 %, green `#6ECD82` at 45 %, blue `#6EB9F0` at 45 % | `#E6BE28` at 36 %, `#50B46E` at 40 %, `#5096DC` at 42 % | what the user has marked; what is looked for and what is being said go over it |
| doubt | `#CC8C26`, a wavy line | the same | a word the model was unsure of |

People, in the order they are met. Told apart in light and dark, and by those who mix up red and green; never the accent:

| | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Light | `#2F63B0` | `#9A4A12` | `#1B7461` | `#B0342C` | `#7A6200` | `#4F5B6B` |
| Dark | `#8FB1EA` | `#E8A667` | `#6CCDB4` | `#F2958C` | `#D9C24F` | `#B4BECB` |

Colour is never alone: a person has a name beside it, a match has a count, doubt has its line. Text on its ground has a contrast of
at least 4.5, and what is drawn at least 3, apart from *quiet*, which carries nothing that is not said elsewhere. On Linux and Windows the
computer's own colours can take the place of these.

## Type

Inter to read, Space Grotesk for headings on the website and for the start page's title. In the apps one scale, each size 1.2 times the last; they follow the size of
text the computer is set to.

| Size | For |
|---|---|
| 14 | times, names, notes, tips |
| 17 | the transcript, 1.45 apart, in a column of at most 740. The user can have it from 12 to 32, 1.25, 1.45 or 1.75 apart, and in Serif or Mono |
| 20 | headings in dialogs |
| 29 | the start page's title |

Weights: 400 to read, 600 for names and what can be pressed, 700 for titles. Times are set in figures of one width. Sentence case everywhere.

## Space and shape

Steps of 4: 4, 8, 12, 16, 24, 36. 14 between turns, so that a turn is a paragraph without a line around it. Three radii: 12 for cards and dialogs, 8 for
buttons and fields, round for play and for the one main button of a page. No shadows but under what lies on top of the window.
What can be pressed is at least 34 high in the player and 24 elsewhere.

## The window

From the top: **title bar** (open, undo, redo · name · find, export, menu), a **banner** when there is something to settle, the **find bar** when it is asked for,
the **text** with its margin, and low over the text the **bar**.

- **Margin**: time in muted, name in the person's colour, only when somebody else begins. A quiet bar 3 wide beside what has been checked.
  All of it can be pressed: who is this?
- **The video**, when there is one: corners as on cards, no frame, at least 320 wide beside the text or 150 high above it. The edge between can be dragged.
- **The subtitle** on it: white on black at 62 %, corners 4, an eighteenth of the picture's height. It is dragged to one of nine places; the hand says so.
- **The bar** (as in Elg): one card, 12 round, raised, at most 760 wide, 14 from the bottom, with a soft shadow and a hairline. The text goes on behind
  it, and the line being worked on is never behind it: it moves up when the cursor would be hidden.
- **Cards** stand 8 above the bar, look like it, and come one at a time: **timing** (Sync, the steps, Auto-sync) and
  **Aa** (font, size and line spacing). While text is selected, the buttons that style it are there, and go with the selection. Esc or the same
  key takes a card away. "Back to the sound" and toasts stand
  above them.
- **The whole recording**: a slider as a line 3 high along the top edge of the bar, heather as far as it has been played. Its handle shows
  when it is pointed at or has the focus.
- **The controls**, one row: five seconds back, play, five seconds on, time, the sound close by, the length, speed, "Checked to here" as a tick, and "Aa" for styling.
- **The sound close by**: one strip 32 high, 20 seconds with the playhead in the middle. Bars 2 wide with 1 between, never lower than 2, all in
  *quiet*; those of the word being said in the accent. Nothing else in it has a colour.
- **What Ravn is doing**, or how far the text is checked: small, under the name in the title bar. Doubtful words are counted in a round button beside Find,
  which goes to the next one.
- **All commands** (Ctrl+Shift+P): a field and a list, each with its key; only what can be done now, and people by their names. The list of keys
  and every tip are made from the same list of actions, and show the user's own keys when they have changed them.
- **A narrow window** (under 640) gives up what is on the keyboard anyway: the skips, the length, the speed buttons and the count of doubtful words.

## States

| | How it is shown |
|---|---|
| Nothing open | the start page: one card to drop things on, two buttons, and the last eight transcripts |
| Transcribing | a thin line of progress over the text, and "Writing: 0:25 of 1:30" under the name. The text can be edited at once |
| Something to settle | one banner, one sentence, at most one button. The most serious goes first: not saved, no recording, not finished |
| Something done | a toast, in the past tense, that says how to take it back. It stands over the text and never over the bar |
| Something wrong | what happened and what to do, in the user's words. No codes, and never only "error" |
| A choice that cannot be taken back | a dialog; the safe answer is the default |
| Focus | a ring 2 wide in the accent |

## Motion

The waves move because the sound does. The text glides when it follows, and a banner slides in; nothing else moves, and nothing for longer than
a fifth of a second. For those who ask for less motion the text jumps instead of gliding. Following stops the moment the user types, scrolls or
clicks, and "Back to the sound" is offered when the word being said is out of sight.

## Words

Plain, short, sentence case, no exclamation marks. The user "writes", "corrects" and "checks"; Ravn "listens" and "writes down". *Transcript*, *recording*,
*speaker*, *turn* and *doubtful word*, and no other names for them. Buttons are verbs. In Norwegian: *transkripsjon*, *opptak*, *taler*, *replikk* and
*usikkert ord*. The verb is *transkribere*, as at the universities, and never *skrive ut*, which also means to print.

**No instructions in the window.** A label is the word people already use for the thing (*Sync*, *Line spacing*, *Rewind on pause*), never a sentence about
how Ravn works. When something seems to need explaining, change what it does until it does not: the buttons for styling need no "for what is
selected", because they come when something is. Sentences are only for errors, for what cannot be undone, and for consent.

 English in the code is the key, and everything is in Norwegian too
(`scripts/check-words.py`). On the website, only what has been tried is said to work.

## The website

Drawn scenes by day and by evening, a raven that is the same in all of them, scenery only along the bottom edge and never behind text, real pictures of the
app with an invented interview. A thing is drawn with one clear outline and two or three tones, lit from the sun; no hairs, specks or grain, and calm space
around it. What cannot be seen when the picture is small is left out.

The pages go into depth: what brings people here, a handbook that is useful with any program, and plain pages about limits and alternatives. What others have
found out has a link; what we have not tried is said.

**Any page can be the first one somebody sees.** They came from a search with a job, and have not seen the front page. So the heading is the job or the
question in their own words, the first paragraph answers it, and under it stands who can use Ravn today: free, for Linux, Mac and Windows being made, and
where to go if that is not you. A page for a situation then has what they might say, what to do, where Ravn stops, and where to read on. The front page
follows the jobs in `docs/product/jobs.md` in the order they matter. A page for another reader, such as the one who decides at a university, says who it is
for in its first line and only states what can be checked. The last band of a page fits what the page was about.

`web/draw.py` makes the drawings. `web/build.py` writes the pages from `front.py`, `pages.py` (the situations), `handbook.py`, `known.py` (limits, alternatives,
for IT and the small print), `parts.py` (the pieces) and `sources.py` (the links to where things are from).
