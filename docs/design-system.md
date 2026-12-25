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
| 17 | the transcript, 1.45 apart, in a column of at most 740 |
| 20 | headings in dialogs |
| 29 | the start page's title |

Weights: 400 to read, 600 for names and what can be pressed, 700 for titles. Times are set in figures of one width. Sentence case everywhere.

## Space and shape

Steps of 4: 4, 8, 12, 16, 24, 36. 14 between turns, so that a turn is a paragraph without a line around it. Three radii: 12 for cards and dialogs, 8 for
buttons and fields, round for play and for the one main button of a page. No shadows but under what lies on top of the window.
What can be pressed is at least 34 high in the player and 24 elsewhere.

## The window

From the top: **title bar** (open, undo, redo · name · find, export, menu), a **banner** when there is something to settle, the **find bar** when it is asked for,
the **text** with its margin, and the **player**.

- **Margin**: time in muted, name in the person's colour, only when somebody else begins. A quiet bar 3 wide beside what has been checked.
  All of it can be pressed: who is this?
- **The video**, when there is one: corners as on cards, no frame, at least 320 wide beside the text or 150 high above it. The edge between can be dragged.
- **The timing bar**, when asked for: under the title bar like the find bar; one sentence that says what to do next, one main button.
- **The whole recording**: a slider as a line 3 high along the top edge of the player, heather as far as it has been played. Its handle shows
  when it is pointed at or has the focus.
- **The controls**, one row: five seconds back, play, five seconds on, time, the sound close by, the length, speed.
- **The sound close by**: one strip 32 high, 20 seconds with the playhead in the middle. Bars 2 wide with 1 between, never lower than 2, all in
  *quiet*; those of the word being said in the accent. Nothing else in it has a colour.
- **The status line** last, in small type: what Ravn is doing or how far the text is checked; doubtful words; and "Checked to here".
- **A narrow window** (under 640) gives up what is on the keyboard anyway: the skips, the length and the speed buttons.

## States

| | How it is shown |
|---|---|
| Nothing open | the start page: one card to drop things on, two buttons, and the last eight transcripts |
| Transcribing | a thin line of progress over the text, and "Writing: 0:25 of 1:30" in the status line. The text can be edited at once |
| Something to settle | one banner, one sentence, at most one button. The most serious goes first: not saved, no recording, not finished |
| Something done | a toast, in the past tense, that says how to take it back. It stands over the text and never over the player |
| Something wrong | what happened and what to do, in the user's words. No codes, and never only "error" |
| A choice that cannot be taken back | a dialog; the safe answer is the default |
| Focus | a ring 2 wide in the accent |

## Motion

The waves move because the sound does. The text glides when it follows, and a banner slides in; nothing else moves, and nothing for longer than
a fifth of a second. For those who ask for less motion the text jumps instead of gliding. Following stops the moment the user types, scrolls or
clicks, and "Back to the sound" is offered when the word being said is out of sight.

## Words

Plain, short, sentence case, no exclamation marks. The user "writes", "corrects" and "checks"; Ravn "listens" and "writes down". *Transcript*, *recording*,
*speaker*, *turn* and *doubtful word*, and no other names for them. Buttons are verbs. English in the code is the key, and everything is in Norwegian too
(`scripts/check-words.py`). On the website, only what has been tried is said to work.

## The website

Drawn scenes by day and by evening, a raven that is the same in all of them, scenery only along the bottom edge and never behind text, real pictures of the
app with an invented interview. `web/draw.py` makes the drawings, `web/build.py` the pages.
