# How Ravn is put together

    recording ─▶ ravn-engine (own process) ─▶ JSON lines ─▶ ravn-core ─▶ window
                                                              └─▶ interview.ravn beside the recording

| | |
|---|---|
| `crates/core` | the transcript, editing and undo, finding, exports, saving. No screen and no network |
| `crates/engine` | reads the sound, tells voices apart, writes the words down; downloads the models |
| `crates/gtk` | the Linux window, straight on the core |
| `crates/service` | the core as a helper process, for the other two. The protocol is at the top of `main.rs` |
| `apps/mac`, `apps/windows` | SwiftUI with AppKit's text view; WinUI 3 |
| `site`, `web` | the website. Edit the files in `web` (`build.py` says which) and `site/style.css`, not the pages |

Read the [design](docs/superpowers/specs/2026-12-25-ravn-design.md) first, and the
[jobs](docs/product/jobs.md) it is there for. A change to a rule about saving or about what the engine
may do starts in `spec/Ravn.tla`.

## Build it

On Debian or Ubuntu, with Rust in place:

    sudo apt-get install cmake clang libgtk-4-dev libadwaita-1-dev libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
    cargo build --release -p ravn -p ravn-engine

To play recordings when it runs, the window uses GStreamer's plug-ins good and libav
(`gstreamer1.0-plugins-good gstreamer1.0-libav`; on Arch `gst-plugins-good gst-libav`).
`target/tmp/gst-nolibav` in a test can stand in for a computer without one of them: a folder of links to
all plug-ins but that one, given as `GST_PLUGIN_SYSTEM_PATH_1_0` with a `GST_REGISTRY_1_0` of its own.

## Check it

    cargo test --workspace
    python3 scripts/check-words.py                      # every text is in Norwegian too
    spec/check.sh tla2tools.jar                         # the promises hold
    python3 spec/mutants.py tla2tools.jar               # and the check notices when they do not

See the window without having one: `scripts/drive.sh` starts the app on a screen that isn't there, types,
clicks and takes pictures (sway, grim, wtype). `scripts/measure.sh FILE.ravn` tells how long a key takes to be seen.

While working, `cargo build --profile quick` is much faster than `--release`.

| Variable | |
|---|---|
| `RAVN_ENGINE` | another engine, such as a script that pretends |
| `RAVN_MODELS` | where the speech models are |
| `RAVN_DATA` | settings and earlier versions |
| `RAVN_MEASURE` | write timings to the terminal |

## Texts

The English text in the code is the key. Add its translation to `crates/core/src/words/nb.json`.
