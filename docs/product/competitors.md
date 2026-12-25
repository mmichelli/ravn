# Competitors

Checked December 2026. Prices are as shown on the linked pages in December 2026.

How to read this:

- **Unverified** means no source we could open confirmed it. It does not mean the feature is missing.
- **(secondary)** means the source is press, a directory or a rival vendor, not the maker.
- No product was installed or timed. Everything here comes from pages, docs, code and user reports.

## Summary

1. **Vibe is the closest rival, not MacWhisper.** It is free, local, on Linux, Mac and Windows, runs Parakeet v3, names speakers, and [rebuilt its transcript editing in 3.1.0](https://github.com/thewh1teagle/vibe/blob/main/i18n/changelog/3.1.0.md). "Free, local and cross-platform" is not a difference by itself. The editor has to be.
2. **Long files are where editors fail, and users say so.** Sonix documents lag and offers pages of about 10 minutes. Descript advises splitting the project. A Premiere user spent 15 hours on a 5-hour interview.
3. **Parakeet v3 does not support Norwegian.** It is [not among the 25 listed languages](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3). NB-Whisper is required for Norwegian, not an optional extra.
4. **The Norwegian side has models and servers, but little correction.** UiO's Autotekst sends users to [a text editor or a third-party subtitle tool](https://uio.no/english/services/it/video-sound/autotekst/help/edit.html). VG's free Jojo has NB-Whisper and inline editing, but only on Mac, and its last listed version is from February 2025.

## Overview

| Product | Platforms | Runs | Price | Norwegian |
|---|---|---|---|---|
| [Vibe](https://github.com/thewh1teagle/vibe) | Linux, Mac, Windows (Tauri, web UI) | Local | Free, MIT | Through Whisper; NB-Whisper not in the English model docs |
| [MacWhisper](https://macwhisper.com/) | Mac; iOS version mentioned | Local, optional cloud | Free; Pro €64 once | "100 languages"; NB-Whisper unverified |
| [TrueScribe](https://truescribe.app/) | Windows, Linux AppImage | Local, optional cloud | Free; Pro $64 once | Through Whisper; quality unverified |
| [noScribe](https://noscribe.de/en/) | Windows, Mac, Linux | Local | Free, GPL-3.0 | About 60 languages; [custom Whisper models](https://github.com/kaixxx/noScribe/releases/tag/v0.6) |
| [Buzz](https://github.com/chidiwilliams/buzz) | Windows, Mac, Linux | Local | Free, MIT | Through Whisper and Hugging Face models |
| [aTrain](https://github.com/aTrainTranscription/aTrain) | Windows; Mac and Debian in beta | Local | Free, AGPL-3.0 | Unverified |
| [Subtitle Edit 5](https://github.com/SubtitleEdit/subtitleedit) | Windows, Mac, Linux (Avalonia) | Local, optional cloud | Free, MIT | Depends on engine |
| [InqScribe 3](https://www.inqscribe.com/) | Mac, Windows | Local | [$79 once, $39 student, $10 for 10 days](https://www.inqscribe.com/pricing.html) | Unverified |
| [f4](https://www.audiotranskription.de/en/prices/) | Windows, Mac, Linux [(secondary)](https://europeanpurpose.com/tool/f4-audiotranskription) | Desktop editor, [cloud transcription in Germany (secondary)](https://europeanpurpose.com/tool/f4-audiotranskription) | From €149 for 6 months; hours from €23 for 2 | Unverified |
| [Jojo Transcribe](https://apps.apple.com/app/id1659864300) | Mac | Local | Free | Yes, NB-Whisper download |
| [Autotekst](https://uio.no/english/services/it/video-sound/autotekst) | Web | UiO servers | Free for UiO; other non-commercial bodies can buy | Yes, NB-Whisper |
| [Good Tape](https://goodtape.io/languages/) | Web | Cloud, EU | Not readable on the pricing page | Yes |
| [Descript](https://www.descript.com/pricing) | Desktop app and browser | Cloud | Free; $16 to $65 per person per month | [Yes](https://help.descript.com/script-editing/supported-transcription-languages.md) |
| Trint | Web | Cloud | [About $80 to $100 per seat per month (secondary, rival)](https://sonix.ai/resources/trint-pricing/) | [Yes](https://info.trint.com/knowledge/what-languages-does-trint-support-trint-help-center) |
| [Sonix](https://sonix.ai/pricing) | Web | Cloud | $10 per hour, or from $25 per month | [Yes](https://sonix.ai/languages/transcribe-norwegian-interviews) |
| Happy Scribe | Web | Cloud | [$17, $29 or $89 per month (secondary, rival)](https://sonix.ai/resources/happy-scribe-pricing/) | [Has a Bokmål page](https://www.happyscribe.com/transcribe-norwegianbokmal-norway), content not readable |
| [Otter](https://otter.ai/pricing) | Web; other clients not checked | Cloud | Free; Pro $16.99, Business $30 per month | Not in the 17 listed languages |
| [Rescript](https://github.com/wassgha/rescript) | Browser, Electron | Local | Free for noncommercial use | Unverified |
| [Toaster](https://github.com/alexmpowers/toaster) | Windows, Linux (Tauri) | Local | Free, MIT | Unverified |
| [oTranscribe](https://github.com/oTranscribe/oTranscribe) | Web | In browser, manual typing | Free, MIT | Not relevant, no recognition |
| [Express Scribe](https://www.nch.com.au/scribe/index.html) | Windows, Mac | Local player | Free version; Pro price not shown | Not relevant |
| [Aegisub](https://github.com/TypesettingTools/Aegisub) | Cross-platform desktop | Local | Free | Not relevant, manual timing |

## Direct rivals: local transcription with an editor

### Vibe

- **Correction:** click a line and the caret lands where you clicked. Enter, Tab and arrows move between lines, and Escape reverts. The spoken line is lit, the view follows, and a timestamp click plays from there ([3.1.0](https://github.com/thewh1teagle/vibe/blob/main/i18n/changelog/3.1.0.md)).
- **Speakers:** rename one label and it changes everywhere, or move a single line to another speaker ([3.1.7](https://github.com/thewh1teagle/vibe/blob/main/i18n/changelog/3.1.7.md)).
- **Find and replace:** a replace-all feature was [added in 2.1.0](https://github.com/thewh1teagle/vibe/blob/main/i18n/changelog/2.1.0.md). Whether it survived the rebuilt editor is unverified.
- **Missing:** deleting lines, editing timestamps and redoing a passage were [requested in September 2026, and the request is still open](https://github.com/thewh1teagle/vibe/issues/1567). We found no confidence marking.
- **Long files:** scrolling a one-hour transcript [stuttered](https://github.com/thewh1teagle/vibe/issues/1449). That issue is closed, and the current code [draws only visible rows](https://github.com/thewh1teagle/vibe/blob/main/desktop/src/pages/main/hooks/use-transcript-view.ts). Recordings over three hours could [come out as a short fragment, listed as fixed in 3.4.0](https://github.com/thewh1teagle/vibe/blob/main/i18n/changelog/3.4.0.md), released in December 2026.
- **Exports:** [SRT, VTT, TXT, HTML, PDF, JSON, DOCX](https://github.com/thewh1teagle/vibe).
- **Threat:** high. It ships often and has already fixed several of the faults listed here.

### MacWhisper

- **Version 14 editor (July 2026):** edit [directly in the main transcript screen](https://9to5mac.com/2026/07/14/macwhisper-14-launches-with-a-new-transcript-editor-faster-performance-more/), insert paragraphs more easily, reassign speakers faster and mark favourites. The same article lists better speed, better Cmd+A and fixes for scrub syncing.
- **Since then:** [up to 8 speakers per recording in 15.2](https://tidbits.com/watchlist/macwhisper-15-2/), and [voice recognition across recordings in 16](https://9to5mac.com/2026/11/27/macwhisper-now-remembers-speakers-voices-across-recordings/), which needs Pro and Apple silicon.
- **Exports:** [SRT, VTT, TXT, MD, PDF, HTML, DOCX and .dote](https://macwhisper.com/).
- **Unverified:** keyboard flow, confidence marking, find and replace, split and merge, and how version 14 behaves on multi-hour files. The product page covers none of these.

### TrueScribe

- **Correction:** [timestamped segments, waveform playback, undo and redo, speaker naming](https://truescribe.app/).
- **Exports:** TXT, SRT and VTT are free. DOCX, PDF, Markdown, JSON and CSV need Pro, as do speakers.
- **Notes:** the same page lists automatic replacement rules for misheard terms and search across transcripts. It does not mention shortcuts or confidence. It has been [listed on AlternativeTo since September 2026](https://alternativeto.net/software/truescribe/about/), and we found no user reviews.
- **Threat:** medium. It is a paid, local editor aimed at Linux and Windows, which is where Ravn starts.

### noScribe

- **Audience:** qualitative researchers and journalists ([README](https://github.com/kaixxx/noScribe)).
- **Correction:** a separate editor app. [Ctrl+Space plays from the cursor and the selection follows the audio](https://noscribe.de/en/docs/usage/). Renaming a speaker is done with find and replace. Version 0.8 added a [seek bar and custom speaker names](https://github.com/kaixxx/noScribe/releases/tag/v0.8).
- **Missing:** [inserting a timestamp](https://github.com/kaixxx/noScribe/issues/363) and [autosave](https://github.com/kaixxx/noScribeEditor/issues/16) are open requests.
- **Speed:** about [1 to 3 hours per hour of interview](https://noscribe.de/en/).
- **Exports:** [HTML, plain text and WebVTT](https://noscribe.de/en/).

### Buzz

- **Correction:** a [table of segments](https://github.com/chidiwilliams/buzz/blob/main/docs/docs/usage/6_transcription_viewer.md) with loop segment, follow audio, 0.5x to 2x speed, search, and keys that move segment edges by 0.5 seconds. That page describes find, not replace.
- **Speakers:** a separate step. In a maintainer's words, once saved ["changes are final"](https://github.com/chidiwilliams/buzz/issues/1331).
- **Exports:** [TXT, SRT, VTT](https://github.com/chidiwilliams/buzz), with DOCX through a plugin.

### InqScribe 3

- **Correction:** [foot pedal and keyboard control, clickable timecodes, custom shortcuts, snippets, and search and replace](https://www.inqscribe.com/). Local Whisper transcription was [added in version 3 (secondary, rival)](https://sonix.ai/resources/inqscribe-review/).
- **Missing:** automatic speaker detection [(secondary, rival)](https://sonix.ai/resources/inqscribe-review/).
- **Exports:** [SRT, WebVTT, SCC, XML and text](https://www.inqscribe.com/).

### Subtitle Edit 5

- **What it is:** a full subtitle workshop, [rewritten to run on Windows, Linux and macOS](https://github.com/SubtitleEdit/subtitleedit/blob/main/docs/features/whats-new-in-se5.md).
- **Recognition:** [many engines, including Parakeet](https://github.com/SubtitleEdit/subtitleedit/blob/main/docs/features/speech-to-text.md), plus speaker detection and forced alignment.
- **Correction:** a grid of subtitle lines with waveform, command palette, custom shortcuts and live spell check. It is built around subtitle lines, not running text with speakers.
- **Lesson:** do not compete on subtitle finishing. Export clean SRT and VTT that open well here.

### Smaller local tools

- **aTrain** has no documented editor. Users asked for one [in 2024](https://github.com/aTrainTranscription/aTrain/issues/50) and [in 2025](https://github.com/aTrainTranscription/aTrain/issues/63), where the team recommended MAXQDA for cleanup. It exports for MAXQDA, ATLAS.ti and NVivo, and is [being rolled out by the city of Kiel](https://github.com/aTrainTranscription/aTrain/releases/tag/v1.5.0).
- **[transcribee](https://github.com/bugbakery/transcribee)** has a local desktop app and a collaborative web version. Its README says concurrent editing causes significant performance problems.
- **Toaster and Rescript** edit media by deleting words. [Toaster](https://github.com/alexmpowers/toaster) exports cut media, SRT, VTT and script text. [Rescript](https://github.com/wassgha/rescript) also exports editing timelines and is licensed PolyForm Noncommercial, so commercial use needs a separate licence. Both solve a different job.

## Cloud services

| Product | Correction | Long files | Exports |
|---|---|---|---|
| Descript | [`C` corrects a word, Alt+C opens a mode for typing freely, "Correct All" fixes every instance](https://help.descript.com/script-editing/correct-your-transcript.md) | [Over 15 hours fails](https://help.descript.com/script-editing/automatic-transcription); [advises smaller compositions](https://help.descript.com/app-troubleshooting/performance-playback.md) | Not checked |
| Sonix | [Confidence heatmap](https://help.sonix.ai/en/articles/1756215-how-do-i-use-sonix-s-heatmap-to-identify-potential-errors-in-my-transcript), [find and replace](https://help.sonix.ai/en/articles/1756243-how-do-i-use-sonix-s-find-replace-feature), [timecode realignment](https://help.sonix.ai/en/articles/2722241-what-is-the-timecode-realignment-feature) | [Lag documented; optional pages of about 10 minutes](https://help.sonix.ai/en/articles/5321911-why-is-the-sonix-editor-sometimes-slow) | Unverified |
| Trint | [Find and replace, one or all, with custom dictionary](https://info.trint.com/knowledge/find-and-replace-trint-help-center); [shortcut list in the editor](https://info.trint.com/knowledge/keyboard-shortcuts-trint-help-center) | Unverified | Unverified |
| Happy Scribe | [Find and replace](https://help.happyscribe.com/en/articles/6365475-find-and-replace-in-the-transcript-editor) and editable shortcuts, seen only in search results | Unverified | Unverified |
| Otter | Unverified, help pages blocked | [30 minutes per conversation on free, 90 on Pro, 4 hours on Business](https://otter.ai/pricing) | [TXT and MP3 on free; DOCX, PDF and SRT from Pro](https://otter.ai/pricing) |
| Good Tape | Unverified | Unverified | [Has a subtitle export page](https://goodtape.io/export-subtitles/) |

## Manual tools

Express Scribe, oTranscribe and Aegisub are built for work by hand. Together with f4 and MAXQDA they set the expectations of people who transcribe a lot.

- **[Express Scribe](https://www.nch.com.au/scribe/index.html):** foot pedals, hotkeys, constant-pitch speed control.
- **[oTranscribe](https://github.com/oTranscribe/oTranscribe):** Escape pauses, F1 and F2 skip, F3 and F4 change speed. It saves to browser storage every second.
- **[f4](https://www.audiotranskription.de/en/prices/):** formerly f4transkript and f4analyse. A transcription-only licence is €229 for 2 years, or €44 per year for students.
- **[Aegisub](https://aegisub.org/docs/latest/audio/):** waveform and spectrum timing for subtitles and karaoke. [Version 3.5.1 came out in October 2026](https://github.com/TypesettingTools/Aegisub/releases).
- **[MAXQDA](https://www.maxqda.com/help/transcription-audio-video/automatic-transcription/edit-ai-generated-transcripts)** (added here): rewinds automatically on resume, 2 seconds by default and adjustable from 0 to 10. This is worth copying.

## Norwegian side

- **NB-Whisper** is [Apache 2.0, covers Bokmål and Nynorsk, and runs in whisper.cpp](https://huggingface.co/NbAiLab/nb-whisper-large). The model card warns that models may "drop parts of the transcript", and that output is written language that may not match speech word for word. Verbatim variants exist. Correction is part of the job, and missing passages need to be easy to spot.
- **Autotekst** offers [NB Whisper, NB Whisper verbatim, and OpenAI Whisper V2 and V3](https://uio.no/english/services/it/video-sound/autotekst/help/generate.html), with speaker separation, a 4 GB file limit, and TXT, SRT and WebVTT. Its help page suggests a text editor or subtitle-horse.com for corrections. The version for sensitive data [describes preview and download, not editing](https://www.uio.no/english/services/it/research/sensitive-data/help/autotekst-tsd.html).
- **UiB** offers [Whisper inside its SAFE server on request](https://hjelpekort.app.uib.no/en/KI-2736.html), with no editing advice.
- **Jojo Transcribe** was built for VG's journalists. It has [inline editing, line-by-line playback, SRT and VTT](https://apps.apple.com/app/id1659864300). We saw no mention of speakers in the listing, and the latest version shown is 1.7 from 24 February 2025.
- **Huginn Hears** is an [app that transcribes with NB-Whisper](https://github.com/MagnusS0/HuginnHears) and runs in the browser. We saw no mention of an editor.
- We found no Linux or Windows app that ships NB-Whisper together with a synced editor. This was a search, not proof that none exists.

## What users complain about

Quotes are verbatim, including typos. Adobe Premiere is not a competitor, but its forum has the clearest accounts of correcting long interviews.

### The editor slows down on long recordings

- "Anyway im 15hrs into it because Premiere is very slow to respond to editing the transcript. Merge or Split Segments take 7 seconds to repsond." The interview was 5 hours and the user had planned 8 hours of work. [Adobe forum, August 2022](https://community.adobe.com/questions-729/transcription-editing-is-very-slow-1393514)
- "It takes a while to open each sentence to modify, and the same amount of time to move to the next one." This user had 13 hours of material. [Same thread, April 2024](https://community.adobe.com/questions-729/transcription-editing-is-very-slow-1393514)
- "Scrolling while playing is the worst case, and it's also the most common one." [Vibe #1449, August 2026, closed](https://github.com/thewh1teagle/vibe/issues/1449)

### The editor loses your place

- "When saving edited text by pressing ESC or clicking off, the window jumps to the top" and "you lose your place." [Adobe forum, August 2024](https://community.adobe.com/questions-729/transcription-jumps-to-beginning-when-saving-text-edit-1415844)
- "the transcript keeps jumping around everywhere, making it impossible to keep my place and make edits." [Adobe forum, May 2026](https://community.adobe.com/questions-729/transcript-keeps-jumping-around-1561609)
- On returning to a long transcript: "I have to scroll back down to where I left off." [oTranscribe #90, March 2018, open](https://github.com/oTranscribe/oTranscribe/issues/90)

### Corrections disappear

- "When I went to save the transcript as a DOCX file, only the original transcript was saved (without my changes.)" [Vibe #1388, August 2026, closed](https://github.com/thewh1teagle/vibe/issues/1388)
- "it crashed once i left my PC for a while and a few changes were lost." [noScribe Editor #16, October 2026, open](https://github.com/kaixxx/noScribeEditor/issues/16)
- After browser storage fills, the user "keeps typing for hours, and everything after the silent failure is lost on the next reload." [oTranscribe #185, September 2026, open](https://github.com/oTranscribe/oTranscribe/issues/185)
- Jojo fixed the same kind of fault: "Text edits sometimes reverted to original text when using mouse to navigate between text segments." [App Store, version 1.7](https://apps.apple.com/app/id1659864300)

### Audio and text drift apart

- "Usually, the audio is 0,5-3 seconds behind or ahead of the transcript." [noScribe #119, January 2025, open](https://github.com/kaixxx/noScribe/issues/119)
- "the sentence disappears while it is being read aloud." [noScribe #316, June 2026, open](https://github.com/kaixxx/noScribe/issues/316)
- "Now it sounds like Mickey Mouse is talking", about faster playback. [noScribe Editor #21, December 2026, open](https://github.com/kaixxx/noScribeEditor/issues/21)

### Speakers are wrong at the boundary, and slow to fix

- "the first word or two of a turn often end up on the previous speaker's line." [Vibe #1810, December 2026, open](https://github.com/thewh1teagle/vibe/issues/1810)
- "this is the last interview of six and ive been manually fixing them one by one", about sentences split across speakers. [noScribe #152, March 2025, open](https://github.com/kaixxx/noScribe/issues/152)
- "now I have to manually change it and adding the timestamps manually is kind of a pain." [noScribe #141, February 2025, open](https://github.com/kaixxx/noScribe/issues/141)

### The same word is fixed again and again

- "once I’ve corrected it, it feels like I shouldn’t have to do it over and over." The request had 264 votes. [Descript feedback, January 2022](https://feedback.descript.com/feature-requests/p/have-transcript-learn-from-manual-edits)
- "The number of steps needed to fix each transcript error is too high. Selecting words takes too long and is fiddly." Descript marked it shipped in June 2026. [Descript feedback, April 2026](https://feedback.descript.com/telethon/p/reduce-steps-needed-to-correct-transcript-errors)

### People want to know where to look

- On low-confidence marking: "It is so useful and really cuts down on the time that it takes to clean up transcriptions." [Adobe forum, May 2025](https://community.adobe.com/bug-reports-728/low-confidence-words-not-showing-up-in-transcription-1331649)
- In the same thread: "The underlining is not very strong, so they are easy to miss."
- "This allows you to focus on reviewing the lowest confidence words first." [aTrain #63, 2025](https://github.com/aTrainTranscription/aTrain/issues/63)

### Handing over the work

- One person transcribes and others correct: "How can you share a transcribed audio file?" [Buzz #1423, March 2026, open](https://github.com/chidiwilliams/buzz/issues/1423)
- "If you move audio + text to a new location, the connection breaks, even if both files are still in the same folder." [noScribe Editor #15, September 2026, open](https://github.com/kaixxx/noScribeEditor/issues/15)
- Screen readers "can't read the words sequentially" when each word is a custom block. [Rescript #104, September 2026, closed](https://github.com/wassgha/rescript/issues/104)

## Table stakes

Without these, people will have a reason to stay where they are. This list is our judgement from the evidence above.

1. Drop in audio or video and get text, speakers and timings, with nothing uploaded.
2. Click text to play from there, with the spoken words highlighted and the view following.
3. Play, pause, skip back and change speed without leaving the keyboard or losing the caret. Pitch stays constant.
4. Rename a speaker once and it changes everywhere. Move one passage to another speaker.
5. Find and replace across the whole transcript, including speaker names.
6. Undo and redo for every kind of edit.
7. Split and merge paragraphs.
8. Autosave, crash recovery, and exports that always contain the corrections.
9. Export TXT, DOCX, SRT and VTT.
10. Open an existing SRT or VTT together with its audio.

## Gaps Ravn can win on, ranked

1. **Stay instant on recordings of several hours.** Opening, typing, scrolling, splitting and renaming should feel the same at five hours as at five minutes. Sonix and Descript tell users to work in smaller pieces. Set a budget, test it with a five-hour file, and publish the result.
2. **Never lose the place or the work.** Do not move the view after an edit. Reopen at the last position. Save continuously and show that it is saved. Users report this failure in both free and paid tools.
3. **Norwegian done properly on Linux and Windows.** NB-Whisper, Bokmål and Nynorsk, verbatim as a clear choice, and a synced editor in one app. Researchers using Autotekst could also open its SRT or VTT with the audio in Ravn.
4. **Show where to look.** Mark uncertain words clearly, and give one key to jump to the next and play it. Sonix has a heatmap, but we found no local rival documenting confidence marking. Also flag speech with no text, since NB-Whisper may drop passages. Word confidence must be tested for each model before it is promised.
5. **Fix speaker boundaries in one keystroke.** Put the caret where the turn really starts, press a key, choose the speaker, and keep the timings. The noScribe users quoted above do this by hand.
6. **Correct once, apply everywhere.** After a fix, offer the other instances for review, and remember names and terms locally for the next recording.
7. **Keep timings through edits.** Retyped words should hold their place in the audio, so playback and subtitles stay right.
8. **A project that can move.** Text and audio travel together with relative paths, so one person can transcribe and another correct, without an account.
9. **Real native text.** Input methods, spell check and screen readers should work as in other apps on the system. Vibe, Toaster and Rescript use web interfaces.

Being free and local supports all of this, but Vibe, noScribe and Buzz already offer it. It should not be the headline.

## What Ravn should deliberately not do

- **Cut or edit video.** Descript, Toaster and Rescript do this. Deleting a word in Ravn must never touch the recording.
- **Record meetings or join calls.** Otter, MacWhisper and Vibe already cover recording, and it brings a separate set of problems.
- **Add accounts, sync or a cloud fallback.** One exception weakens the promise that nothing leaves the machine.
- **Compete with Subtitle Edit on finishing.** No styling, burn-in, dubbing or reading-speed tools.
- **Become an analysis tool.** Export well to MAXQDA, NVivo and ATLAS.ti instead of adding coding.
- **Offer a wall of engines.** Pick the right model from the language. Subtitle Edit already lists more than ten.
- **Add summaries or chat.** They do not help anyone correct a transcript.
- **Rewrite the text automatically.** Suggest changes, and let the person decide. A transcript is evidence.
- **Build live collaboration.** A project file that can be handed over covers the need we found.

## What we could not verify

- **MacWhisper 14 and later:** shortcuts, confidence, find and replace, split and merge, and long-file behaviour. The maker's changelog was not found. This needs a hands-on test on a Mac.
- **Official prices** for Trint (page not found), Happy Scribe (blocked), Good Tape (no figures readable) and Express Scribe (no figures shown).
- **Editor details** for Otter, Good Tape and Happy Scribe, and Trint's confidence marking and file limits.
- **Reddit.** Searches returned no usable threads, so none are quoted. The G2 and Capterra pages we tried blocked reading, so their review text is left out.
- **Speed claims.** No product was benchmarked. "Slow" here means a user or vendor said so.
- **Norwegian accuracy.** We did not test it in any product.
- **Toaster and Rescript** are assumed to be alexmpowers/toaster and wassgha/rescript, the best matches for the names.

### Next checks that would change the plan

1. Correct the same three-hour recording in Vibe, noScribe and MacWhisper, and time it.
2. Run NB-Whisper and Parakeet through Ravn's pipeline and see whether low-confidence words are really the wrong ones.
3. Confirm that Vibe can load an NB-Whisper model. Its [custom model link](https://github.com/thewh1teagle/vibe) suggests it can, which would narrow gap 3.
