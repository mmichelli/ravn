<h1 align="center">Ravn</h1>

<p align="center"><b>Correct the text while you listen.</b></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/img/app/play-en-dark.webp">
    <img src="site/img/app/play-en-light.webp" width="760" alt="A transcript in Ravn: times and speakers in the margin, the word being said marked in the text">
  </picture>
</p>

<p align="center">
  <a href="https://ravn.michelli.no/download/"><b>Download</b></a> ·
  <a href="https://ravn.michelli.no/guide/">How it works</a> ·
  <a href="https://ravn.michelli.no/handbook/">Handbook</a> ·
  <a href="https://ravn.michelli.no/privacy/">Privacy</a> ·
  <a href="https://ravn.michelli.no/for-it/">For IT</a> ·
  <a href="https://ravn.michelli.no/no/">Norsk</a>
</p>

Ravn turns a long recording into a text you can vouch for. It transcribes the recording on your own
computer, with who said what and when. Then you correct the text while the sound plays, without taking
your hands off the keyboard. For interviews, oral history, meetings and subtitles. Ravn is
Norwegian for raven.

- **Tab** plays and stops, and steps back a little each time you stop. The word being said is marked.
- **Typing never waits**, in a transcript of ten minutes or ten hours.
- **A name that is wrong in three ways** is put right in one go.
- **Enter, then Ctrl+2** splits a turn and gives the rest to the second speaker.
- **Click a sentence** and the recording, or the film beside the text, goes there. Times that are off can be moved, or tied
  to what you hear.
- **Ctrl+Shift+P** finds everything Ravn can do, by typing. The keys can be changed.
- **Subtitles on the picture**, as the file will have them. Drag one to where it should be.
- **Bold, italic, underline and three colours** for what stands out, and they come along to Word.
- **It knows how far you have checked**, and takes you back there tomorrow.
- **A transcript made elsewhere** (Word, text, Markdown, subtitles, Whisper's JSON) can be brought in, and
  Ravn finds the time of each word in the recording without changing a letter.
- **People you have named** can be known by their voice in later recordings, if you turn it on for them.
- **Exports** laid out for Word, NVivo, MAXQDA and ATLAS.ti, and subtitles (SRT, VTT).

The recording and the text stay on your computer. Ravn goes online for one thing, its speech models, and
asks first. There is no account.

The first draft has mistakes in it, also where Ravn does not mark any. That is what the editor is for.

## Where it is

| | |
|---|---|
| Linux | works; GTK 4.14 and libadwaita 1.5 or later, as on Ubuntu 24.04. To play the recordings it uses GStreamer's plug-ins good and libav |
| Mac, Windows | being made: built and started on GitHub's machines at every change, and not yet used by anybody on their own computer |

## Build it

    cargo build --release -p ravn -p ravn-engine
    packaging/linux/make-tarball.sh        # target/ravn-linux-x86_64.tar.gz, with an installer

[DEVELOPERS.md](DEVELOPERS.md) says how it is put together and how it is tested.
Ravn is [MIT licensed](LICENSE); what it is built on is in [THIRD-PARTY.md](THIRD-PARTY.md).
