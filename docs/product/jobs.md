# The jobs people hire Ravn for

From public sources read on 25 December 2026: research papers, university and archive guides,
help pages, style guides, and what users write in forums and issue trackers. **Nobody has been
asked about Ravn, and Ravn has not been tried yet.** The tests below are there to be run.

How to read this:

- **Quoted text with a link** is evidence. The quotes were checked against the page, except those
  marked *(search copy)*, where the site refused to be read and only a search extract was seen.
- **(Inferred)** is my conclusion from the evidence.
- **(Unverified)** is something I could not confirm.
- Every number in an acceptance test is **my proposal**, unless a source is given.

Weak spots: Reddit could not be read, so ordinary transcribers are thinly covered. Most of the
forum evidence is about Premiere, Descript and noScribe. Podcasters and subtitlers are less well
covered than researchers.

## The short version

**Lead with job 1: correct a long recording against its audio.** Everything else either serves that
job or is a condition for being allowed to do it.

| Rank | Job | Who has it most | How strong the evidence is |
|:-:|---|---|---|
| 1 | Correct hours of transcript with the audio in sync | Everybody | Strong |
| 2 | Get names, terms and speakers right everywhere | Everybody | Strong |
| 3 | Keep a confidential recording on my own machine | Researchers, journalists | Strong |
| 4 | Stop, and carry on another day, with nothing lost | Anyone with more than an hour | Medium |
| 5 | Hand it to the next tool without repairing it | Researchers, subtitlers | Strong for researchers |

## The jobs, with the evidence

### 1. Correct a long recording

*When the machine has made a draft of a long recording, I want to read, listen and fix in one
movement, so I can vouch for the text without spending days on it.*

- In a case study of 12 interviews, a doctoral student used "22 hours and 21 minutes manually
  correcting all 12 interviews". It took "19 work sessions" for about 9 hours 40 minutes of audio,
  "averaging 2 hours and 19 minutes per hour of interview", with 17.4% of the words wrong at the
  start. ([Halving transcription time](https://arxiv.org/pdf/2503.13031))
- The same paper puts typing from scratch at "5 to 10 hours" for an hour of interview.
- Correction does not always pay. An oral-history paper says it is "often equalling or exceeding
  (!) an effort equivalent to starting with manual transcription from scratch".
  ([2024](https://arxiv.org/pdf/2405.02333))
- OsloMet warns staff of the same: "the time you need to rewrite material may take as long as if
  you had transcribed everything manually from the start."
  ([OsloMet](https://ansatt.oslomet.no/en/transkribering))
- A slow editor destroys the gain. One Premiere user waited "anywhere from 2-20 seconds" after an
  edit: "multiplied over a 49 minute project this has wasted hours."
  ([Adobe forum, 2023](https://community.adobe.com/questions-729/terrible-performance-when-editing-transcripts-1409630))
- Playback that stops when you type also hurts. A noScribe user asks that "the audio doesn't
  automatically stop when you change minor things in the editor, so you can correct single words
  easily". ([noScribe #174](https://github.com/kaixxx/noScribe/issues/174))

### 2. Names, terms and speakers

*When the same name is wrong in forty places, or two people are mixed up, I want to put it right
once, so nobody is misquoted and the text can be searched.*

- The University of Florida's oral-history guide: "If you verify and correct the spelling of a name,
  be sure to correct every occurrence."
  ([SPOHP](https://oral.history.ufl.edu/wp-content/uploads/sites/214/SPOHP-Style-Guide-2016.pdf))
- "It's so tedious to have to fix brand names that have been transcribed a dozen different ways in
  a transcript." ([Descript user](https://feedback.descript.com/feature-requests/p/transcription-glossary-1))
- NYU's library, on correcting radio programmes: "Of paramount importance was making sure that the
  captions correctly identified who was speaking".
  ([NYU](https://wp.nyu.edu/library-dlts/2020/12/23/transcription-correction-for-the-soul-of-reason-tapes))
- Generic labels such as "Speaker 1" mean "a lot of manual cleanup afterward".
  ([noScribe #250](https://github.com/kaixxx/noScribe/issues/250))
- Researchers looked for "domain-specific terms and phrases where mistakes changed the meaning".
  ([interview study, 2026](https://arxiv.org/pdf/2609.31191))

**Invented text belongs here too**, and is the most dangerous error because it reads well. "Roughly
1% of audio transcriptions contained entire hallucinated phrases or sentences", and 38% of those
carried some harm. The authors link it to long pauses.
([Careless Whisper](https://arxiv.org/pdf/2402.08021)) The recordings were from 2023, and many of the
speakers had aphasia, so the rate should not be carried over to other speech or newer models.

### 3. Keep it on my own machine

*When I have promised somebody confidentiality, I want the recording never to leave my computer, so I
can keep that promise and show how.*

- McMaster: "Offline transcription or professional human transcription with confidentiality
  agreements should be used for high-risk data".
  ([McMaster](https://research.mcmaster.ca/home/support-for-researchers/research-resources/askresearch/transcription/))
- Freedom of the Press Foundation: uploading "means giving a copy of that — sometimes sensitive —
  recording over to a company".
  ([FPF](https://freedom.press/digisec/blog/how-secure-are-journalists-favorite-transcription-tools/))
- "It is very useful to have a tool like this where you can rely on the protection of the data."
  ([noScribe #363](https://github.com/kaixxx/noScribe/issues/363))

The Norwegian rules are in [their own section](#confidentiality-in-norway).

### 4. Carry on another day

*When I have to stop in the middle, I want to come back to the same place with everything kept, so I
can do a long recording in the hours I have.*

- The student above needed 19 sittings for 12 interviews.
- Florida's guide assumes several people and days: a transcript goes through draft, audit edit and
  final edit, and "when you finish your work each day, you must fill out a work log".
- Lost work is a real complaint. In Premiere, "the changes I literally just made reverted back to
  what they were originally" (same thread as in job 1).
- oTranscribe tells its users that browser storage is "notoriously unreliable" and to export
  regularly. *(search copy)* ([oTranscribe help](https://otranscribe.com/help))

I found nobody who describes how they find their place again. That people need a marker for how far
they have checked is **(Inferred)**.

### 5. Hand it on

*When the text is right, I want it in the form the next tool reads, so I can start the real work.*

- aTrain's authors found that other local tools "lack output formats that integrate into common QDA
  software such as MAXQDA or ATLAS.ti". ([aTrain](https://arxiv.org/pdf/2310.11967))
- Names put right in noScribe's editor did not reach the VTT file: "This is a problem with
  subsequent analysis." ([noScribe #202](https://github.com/kaixxx/noScribe/issues/202))
- One release wrote "only a single timecode" for the whole file, which "renders the feature
  unusable". ([noScribe #309](https://github.com/kaixxx/noScribe/issues/309))

Journalists have a smaller version of this job: one quote, checked. Freedom of the Press Foundation
advises "double-checking the quote against the original audio".
([FPF](https://freedom.press/digisec/blog/advice-column-should-i-be-concerned-about-ai-transcription-tools/))

## The main job, step by step

*From a recording to a text I can vouch for.* The pain score, from 1 to 5, is **my judgement**.

| Step | What people do today | The friction | Pain |
|---|---|---|:-:|
| **Get permission** | Check the data class, the consent and the approved tools | Cloud tools are often ruled out for the recordings that matter most | 4 |
| **Set up** | Install a model, choose a language, perhaps list names | Models and settings mean nothing to them (Inferred) | 3 |
| **Transcribe** | Leave the computer to it | 2 to 3 times the length of the recording on 2023 laptop processors ([aTrain](https://arxiv.org/pdf/2310.11967)) | 3 |
| **Name the speakers** | Listen to the start, then find and replace "S1:" | Replacing a label does not help where the *split* is wrong | 4 |
| **Listen and correct** | "Read the document as you listen to the audio" (Florida) | Stopping, rewinding, finding the word, lag after an edit | **5** |
| **Fix names and terms** | Web search, then find and replace | The same name is wrong in several ways, so one search misses some | 4 |
| **Hard passages** | Listen "several times on faster and slower speeds"; else "[inaudible 33:05]" | Changing speed and typing the time by hand | 3 |
| **Look for invented text** | Only full listening finds it | It reads well, and a skim passes over it | 4 |
| **Stop and resume** | Save, note the place, come back | Lost edits, lost place | 4 |
| **Remove identities** | Replace names with pseudonyms | It must be complete, and the original kept apart (Inferred) | 3 |
| **Export** | DOCX, TXT, SRT or VTT | Each tool wants the times in another place | 4 |
| **Clean up** | Delete recordings when the project says so | Copies left in caches and backups (Inferred) | 2 |

### How they use playback

- **A short step back on stop.** Express Scribe has "Auto Backstep on Stop", set in milliseconds
  ([NCH](https://www.nch.com.au/scribe/kb/1952.html)). A small team of transcribers calls it "the most
  important of the settings", and uses two seconds.
  ([Transcription Talk, 2008](https://transcriptiontalk.blogspot.com/2008/09/getting-started-configuring-your-pedal.html))
- **Hands stay on the keyboard.** oTranscribe is built on pausing, rewinding and changing speed
  "without taking your hands off the keyboard".
  ([README](https://github.com/oTranscribe/oTranscribe))
- **Pedals** belong to professional and older workflows. How many people who correct machine drafts
  still use one is **(Unverified)**. Keys that can be reassigned would serve many pedals, since
  some can send key presses (Unverified for particular models).
- **Speed** goes both ways: faster through clean speech, slower at hard places.
- **Correcting tires people in another way than typing.** The association for medical transcription
  says "the mental demands of SRT editing are greater, requiring more intense focus and
  concentration". SRT there means speech recognition, not subtitles.
  ([AHDI](https://ahdionline.org/speech-recognition-technology/))

## What pushes, pulls, and holds back

- **Push, away from what they have:** hours of typing; editors that freeze or lose edits; the same
  name corrected again and again; cloud tools they may not use.
- **Pull, towards Ravn:** nothing is uploaded, no account, no price, works on Linux, and an editor
  that stays quick after three hours of speech. The last one has to be proved.
- **Anxiety about Ravn:** Is it accurate in my language and dialect? Did it invent something? Will it
  lose my work? Will my laptop manage? Is it approved where I work? Will it still exist next year?
- **Habit:** Word and a media player do the job. The university already has a service. MAXQDA can
  correct a transcript itself. And some *want* to do it by hand: UiO notes that transcribing brings
  you closer to your own material.
  ([UiO, in Norwegian](https://www.usit.uio.no/om/organisasjon/ffu/dht/aktiviteter/task/task-bloggen/transkribering-kvalforsk.html))

Free and local is not enough to stand out. noScribe is free, open, runs "completely locally" on all
three systems, and has an editor. ([noScribe](https://github.com/kaixxx/noScribe)) What is left to win
is the editing itself. (Inferred)

## Confidentiality in Norway

This is a product reading, not legal advice.

- **A voice is personal data.** OsloMet tells students that a voice on a recording counts, and that
  the project must be reported to Sikt.
  ([OsloMet](https://student.oslomet.no/kom-i-gang-med-lydopptak)) Sikt's own FAQ says the same.
  *(search copy)* ([Sikt](https://sikt.no/tjenester/personverntjenester-faq))
- **An outside transcriber is a data processor.** Sikt's glossary lists transcription as typical
  processor work, which must be regulated by an agreement. *(search copy)*
  ([Sikt](https://sikt.no/tjenester/personverntjenester-forskning/personvernhandbok-forskning/personvernordbok))
- **UiO treats recordings as red data**, because somebody may say something sensitive whatever the
  topic: "På UiO regnes derfor lydopptak som røde data."
  ([UiO](https://www.sv.uio.no/studier/master/iss/Datahandtering/Datahandtering-ved-iss.html))
- **The local alternatives are strong.** UiO's Autotekst takes red data, on UiO's own servers
  ([UiO](https://www.uio.no/tjenester/it/lyd-video/autotekst/)), and a version inside TSD takes black
  data ([UiO](https://www.uio.no/tjenester/it/lyd-video/tsd-autotekst/)). NTNU's service may **not** be
  used for special categories such as health, religion or political views
  ([NTNU](https://i.ntnu.no/wiki/-/wiki/Norsk/Tale+til+tekst)).
- **For Norwegian, both recommend NB-Whisper** from the National Library. UiO's recommendation is a
  *(search copy)*; NTNU's is on the page above.

What follows from it (Inferred):

- Ravn has no server, so its maker should not become a processor merely because somebody uses it. This
  needs a lawyer's eye before the website says so.
- **Local is not the same as approved.** Red data also needs an approved *machine*. UiO's student
  guidance steers people to its own recorder. Never write "GDPR compliant" or "approved by Sikt".
- Crash reports, update checks and logs must never carry file names or text.

I found no Sikt page that rules on speech recognition run on one's own computer. **(Unverified)** Ask
Sikt before claiming anything.

## Universities as a way in

Read on 25 December 2026. Three people arrive from a university, each with a job of their own.

- **The student or researcher asks "may I?" before "how?".** *Get permission* is a step of the main job, and
  the answer is about the computer more than the program.
  - UiO: a recording that holds confidential information, or may come to, is red data, and "Røde data skal
    ikke lastes ned på privat PC eller telefon."
    ([UiO, the Nettskjema recorder](https://www.uio.no/tjenester/it/adm-app/nettskjema/hjelp/diktafon.html))
    The storage guide allows red data on a computer UiO runs, with a fully encrypted disk, and open (green)
    data on a private one. "Gule data skal som hovedregel ikke behandles på privat maskin."
    ([UiO, storage guide](https://www.uio.no/tjenester/it/sikkerhet/lsis/tillegg/lagringsguide.html))
  - OsloMet: "Privat laptop er ikke godkjent for å behandle eller oppbevare lydfiler til forskning."
    ([OsloMet, for staff](https://ansatt.oslomet.no/transkribering))
  - Nord: yellow or red data cannot, as a starting point, be processed on private devices. An exception needs
    written approval from the faculty and an encrypted device.
    ([Nord](https://www.nord.no/en/about/privacy/privacy-protection-in-writing-assignments))
  - USN's library: "Det tryggeste alternativet for dine data er Nettskjema, som også tilbyr automatisk
    transkribering." ([USN](https://bibliotek.usn.no/aktuelt/skal-du-utfore-intervjuer-les-her-forst))

  So for most students with a private laptop the honest answer is the university's own service. Ravn's place
  is on a computer the university runs (Linux today), or with recordings that are open. (Inferred)
- **The one who decides** (IT, research support, the data protection officer) needs facts that can be checked:
  what is sent and when, what is written where, how to run it with no network, who is behind it, and what is
  missing. `site/for-it` is written for them, from the code. One university that lists Ravn among its tools
  would bring more people than a search result does. (Inferred)
- **The lecturer** has to caption video. Uutilsynet says that prerecorded video with sound on a website must
  be captioned, in the public and the private sector, and that automatic captions have to be checked and
  corrected, with who is speaking and the sounds that matter.
  ([Uutilsynet](https://www.uutilsynet.no/veiledning/122-teksting-forhandsinnspilt/1233)) A lecture that anybody
  may see is open data, so the storage rules stand less in the way.
- **The correcting is the part nobody serves.** Autotekst writes the draft on UiO's servers and gives text, SRT
  or VTT ([UiO](https://www.uio.no/tjenester/it/lyd-video/autotekst/)). For larger changes its own help points
  to an outside service for editing subtitles
  ([UiO](https://www.uio.no/tjenester/it/lyd-video/autotekst/hjelp/rediger.html)). A draft from the
  university's service, corrected in Ravn where the recording may be, is where the two meet. Not tried with
  a file from Autotekst itself.

What follows (Inferred): the site answers "may I?" before it offers the download, sends students to their
university first, gives them a page to send on, and never says *approved*. The handbook is the door for those
who cannot use Ravn at all, and for those who teach. Universities say *transkribere*, *transkribering* and
*transkripsjon*, and never *skrive ut* (which also means to print), so the site and the app do the same.

Tried on 25 December 2026: with the models in place and the network taken away (`unshare -rn`), the engine
transcribed 90 seconds of English and 90 seconds of Norwegian to the end.

What four hypothesised visitors showed (25 December 2026; made-up people walking the site, so each point is a
question to put to a real one):

- **A student who recorded with Nettskjema has the draft already, and may correct it there.** UiO transcribes
  what is delivered to Nettskjema with Autotekst
  ([UiO](https://www.uio.no/tjenester/it/adm-app/nettskjema/hjelp/diktafon.html)), and OsloMet says the recording
  can be heard there while the text is proofread, without downloading
  ([OsloMet](https://ansatt.oslomet.no/transkribering)). The university page says this before it says anything
  about Ravn.
- **"Ask first" needs a name.** A student starts with the supervisor, staff with research support or IT.
- **The one who decides reads past "nothing is sent" to what is written.** Earlier versions are copies of the
  text outside the folder of the recording, and on a managed Linux machine the home folder is often a network
  share. `RAVN_DATA` moves them, and nothing turns them off. Voice memory is the other thing they stop at.
  Both are on the page for IT, and both are things the app could do better (see below).
- **The lecturer has captions already, and Windows.** Their job is correcting a caption file, not making one,
  and the first answer is the video system itself (Panopto, or where the video is published). Ravn is the
  answer on Linux only.
- **A researcher on Linux wants the whole way to NVivo, and a version to cite.** The exports are untried in
  the programs, and the page now says so where it first names them.

What the app could do about it (not done): a way to turn earlier versions off or keep them beside the
recording, a way to take the voice switch away for an installation, and a signed or attested download.
A private place to report a security hole is there since 25 December 2026: GitHub's private vulnerability
reporting is on for the repository, and the page for IT links to it.

## What the next tool reads

| Next tool | What its own help says | What Ravn should write |
|---|---|---|
| **NVivo, Windows** | DOC, DOCX, RTF or TXT; paragraphs that **start** with a time, or a table with time, speaker and text. The page read does not list SRT or VTT. ([NVivo 14](https://help-nv.qsrinternational.com/14/win/Content/files/import-audio-video-transcripts.htm)) | DOCX table |
| **NVivo, Mac** | Plain text only. The speaker's name must be followed by a colon and a space. ([NVivo 14](https://help-nv.qsrinternational.com/14/mac/Content/files/import-audio-video-transcripts.htm)) | TXT |
| **MAXQDA** | DOCX preferred; also RTF, VTT and SRT. Times "at least at the **end** of each paragraph", for example `[h:mm:ss]` or `#hh:mm:ss-x#`. ([MAXQDA](https://www.maxqda.com/help/import/transcripts)) | DOCX, time last |
| **ATLAS.ti** | VTT, SRT, TXT, DOCX and RTF *(search copy)*. Reads speakers from VTT and codes them. ([ATLAS.ti](https://manuals.atlasti.com/Win/en/manual/Transcription/ImportingTranscripts.html)) | VTT with voice tags |
| **Word** | – | DOCX, one paragraph for each turn |
| **Video and web players** | SRT or VTT | Both |

**One DOCX does not suit everybody:** NVivo on Windows wants the time first and MAXQDA wants it last.
So the export should ask where the text is going, not for a timestamp pattern. (Inferred)

**Must be in the first release: DOCX, TXT (UTF-8), SRT and VTT**, with DOCX and TXT layouts for NVivo and
MAXQDA. RTF, PDF, CSV, STL and TTML can wait.

Subtitles have limits of their own. Netflix's guide for American English allows 42 characters a line, two
lines and 20 characters a second for adults
([Netflix](https://partnerhelp.netflixstudios.com/hc/en-us/articles/217350977-English-USA-Timed-Text-Style-Guide)),
and each subtitle must last from five-sixths of a second to seven seconds
([Netflix](https://partnerhelp.netflixstudios.com/hc/en-us/articles/215758617-Timed-Text-Style-Guide-General-Requirements)).
The BBC recommends 160–180 words a minute ([BBC](https://www.bbc.co.uk/accessibility/forproducts/guides/subtitles/)).
Paragraphs from an interview cannot be written straight to SRT. They must be split.

## Acceptance tests

Run them on a **four-hour** recording with three speakers, about 40,000 words, on an ordinary laptop of
2020 or so, with the network off. Keep a corrected copy to compare with. Use at least one recording in
Norwegian.

### Job 1: correct a long recording

1. **Typing never waits.** At the start, middle and end of the file, a letter shows within 50 ms at the
   95th percentile, also while playing. No pause is longer than 200 ms.
2. **From word to sound.** Click any word and play: the sound starts within 200 ms, and no more than
   300 ms from the start of the word. Try 20 words spread over four hours.
3. **Sound to word.** The word being spoken is marked. It is still right in the last minute, and after
   500 edits.
4. **Correct while it plays.** Fix one word during playback. The sound carries on, and the text does not
   jump away from the cursor.
5. **Hands on the keys.** Play, stop, step back, change speed, next turn and change speaker, all without
   the mouse and without leaving the text.
6. **Step back on stop.** Stop and start again: it resumes a little earlier. The length can be set,
   and set to nothing.
7. **Speed.** From 0.5 to 2 times, voices keep their pitch.
8. **The one that counts.** Somebody corrects the same 30 minutes in Ravn, and a comparable 30 in Word
   with a media player. Ravn takes less time, with no more errors left. The target is under 2 hours for
   each hour of audio; the study's average was 2 hours 19 minutes.

Where this stands is in the design (docs/superpowers/specs, "Ten hours"): what was measured, on what, and what was not.

### Job 2: names, terms and speakers

1. **Once is enough.** Correct a name that occurs 40 times. All are offered with their context, and can
   be changed together or one by one. One undo reverses them all.
2. **Wrong in several ways.** With three misspellings of one name, all three can be put right without
   three separate hunts.
3. **Whole words.** Changing "Per" leaves "person" alone, and the times of the words still hold.
4. **Rename a speaker.** It takes one action and changes every turn, in the text and in all exports.
5. **Wrong split.** Split a turn in the middle of a sentence and give the rest to somebody else, in at
   most three key presses. Merge two speakers who are one person.
6. **Names beforehand.** Enter ten names before transcribing. Count how many come out right with and
   without. Do not claim an effect that was not measured.
7. **Invented text.** Put two minutes of silence and one of music into a recording. Any text there is
   marked for checking, or absent. The app never says that unmarked text is correct.

### Job 3: on my own machine

1. **Network off.** With the models in place, import, transcribe, edit and export all work.
2. **Watch the wire.** With the network on, capture the traffic through a whole job. No sound, text,
   file name or speaker name leaves.
3. **Say it when it does connect.** Every connection, such as a model download, is started or allowed by
   the user, and the app says what it is for.
4. **Know where it is.** The app shows where project, copies and backups lie. Deleting the project
   removes them, and says what it does not remove, such as the original recording.
5. **Clean logs.** Force an error with a name in the file name. Neither log nor report contains it.

### Job 4: carry on another day

1. **Pull the plug.** Kill the app while typing. At most the last two seconds are gone.
2. **Same place.** Open it the next day: same cursor, same moment in the sound, ready within two seconds.
3. **What have I checked?** It shows how far the text has been checked, and one key goes to the first
   place that has not.
4. **A moved recording.** Move the sound file. The text still opens, and the app asks where the sound is.
5. **A full disk.** Saving fails with a clear message, and the last good version is untouched.
6. **A way back.** Yesterday's version can be opened without replacing today's.

### Job 5: hand it on

1. **The real programs.** Import into current NVivo (Windows and Mac), MAXQDA and ATLAS.ti. Speakers and
   times arrive, and clicking a time plays the right place. Until this is done, write "made for", not
   "works with".
2. **What I see is what I get.** Names corrected in the editor are in DOCX, TXT, SRT and VTT.
3. **Past the hour.** Times after 1:00:00 are right in every format. None is negative, out of order or
   beyond the end.
4. **Subtitles that can be read.** No more than two lines of 42 characters, from 5/6 of a second to 7
   seconds, no overlaps. What breaks the reading speed is listed.
5. **Letters.** Æ, ø, å, quotation marks and dashes survive in all four formats, on all three systems.
6. **A quote.** Copy a passage with speaker and time, paste it, and find that place in the sound again in
   under ten seconds.

## Why job 1 leads

1. **It is where the hours go.** Transcription is the computer's time. Correction is the person's: over two
   hours for each hour of speech in the best evidence found.
2. **Everybody has it.** Export formats and rules differ between trades. Listening and correcting does not.
3. **It is the least well served.** Confidential and free already exists. A quick editor for hours of speech is
   what the complaints are about. (Inferred, from few sources)
4. **If it fails, nothing else helps.** When correcting is slower than typing, people go back to typing, and
   three of the sources above (the oral-history paper, OsloMet, and an older UiO post) say that this happens.

Two conditions come with it: **no lost work** (job 4, tests 1 and 5) and **nothing leaves the machine**
(job 3, tests 1 and 2). They are not reasons to choose Ravn over the others, but one failure is enough
to drop it. Fixing a name everywhere (job 2, test 1) should also be there, since it is part of correcting.

What can wait: pseudonyms, a pedal of its own, shot changes, and sharing between people.

## Still to find out

- Watch five people correct their own recordings, before the shortcuts are settled.
- What Sikt says about transcription on one's own computer.
- Whether times written by Ravn work in NVivo, MAXQDA and ATLAS.ti. Their help pages are not enough.
- How good the models are on Norwegian dialects, and whether marking uncertain words helps or only gives
  false comfort.
- Whether podcasters need this, or stay in the program where they cut the sound.
- Whether files from Autotekst, Teams and Panopto open as they should. Only files of the same kinds have been tried.
- What it takes for one university to list Ravn among its tools: ask one research-support group.
- Most computers a university runs are Windows and Mac, so the university way in is narrow until those versions
  have been used on real machines.
