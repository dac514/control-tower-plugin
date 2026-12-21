# CLAUDE.md

This repository is Control Tower, a dub sound system mixer as a CLAP and VST3 audio effect. It
is written in Rust with nice-plug and egui. It is inspired by Control Tower on
https://talawa.fm, a web app built with the Web Audio API.

`README.md` has the build commands, the layout of the repo, how to measure the CPU load and the
release steps. `CONTRIBUTING.md` has the steps for common tasks: a new language, a new text and
a new host parameter. Each module in `core/` and `plugin/` starts with a comment that says what
it does. This file holds only what they do not say.

## Where the plugin comes from

- The sound engine and the skin began as a port of the web app. The plugin now grows on its own,
  and its sound may depart from the web app. The code is the reference.
- Many comments name the web app, its JS or its CSS. They say where a value or a rule came from.
- Some comments name files in `reference/`, such as `reference/tower.css`. That folder holds the
  notes of the first port. Git ignores it, so a clone does not have it. Nothing needs it: the
  sizes and colours are in `plugin/src/view/theme.rs` and in the constants of `plugin/src/view/`.
- Describe the plugin as "inspired by Control Tower on Talawa.fm". Write nothing about who owns
  what, and nothing about a license other than MIT for the repo and OFL for the fonts.

## Design decisions

- The look matters a lot. The window keeps the feel of 1970s hi-fi and dub: a dark preamp panel
  above a silver effects panel.
- Every display stays visible. A part that is not in use is dark grey, and it gets bright or
  coloured when in use. Nothing in the window appears or goes away. The about dialogue is the
  one exception.
- The window has no help panel. The tips of the controls explain them.
- The tape deck row has seven controls (Drive, Lo Cut, Hi Cut, x2, Sync, Loop and Reverse), a
  tuner dial and a silver face. It has no Mix and no Output.
- Drive is a plain gain on the echo input, up to +18 dB, with no cut at the output.
- The plugin has every section of the web app except the radio. Its name is "Control Tower" and
  its vendor is "Talawa.fm".
- If the window must get lighter, two steps are ready: fewer triangles in the knob caps, which
  hold 22 000 of the 50 000, and 20 frames a second for the meters.

## Workflow

- Before a commit, run the three checks that CI runs: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- After a change to the window, run `cargo test -p control-tower --test render -- --ignored`.
  Then read the PNG files in `target/ui/`. Check the French scenes too: a longer label may not
  fit.
- To test in a host on Linux, build a bundle and install both formats with the commands in the
  README under "Build". Use a debug bundle for a first test of new audio code, and a release
  bundle to judge the CPU load. Check first that no host is running:
  `pgrep -a -i "renoise|morning"`. If one runs, do not install. Ask the user.
- Claude cannot drive a host. Ask the user to test what only a host shows: the sound, automation,
  project load and the real window. Do not report such a change as working before the user
  confirms it.
- Commit only when the user asks.
- Pushing a tag `vX.Y.Z` publishes a release. Ask the user before you push one.
- When the window changes, replace `docs/images/window.png` with the new
  `target/ui/default.png`, and `docs/images/about.png` with `target/ui/about.png`.

## Rules

- `process()` never allocates, locks or reads files. `Engine::new` allocates, so it runs in
  `activate()`. `core/tests/no_alloc.rs` checks the engine.
- Saved projects depend on `CLAP_ID`, on `VST3_CLASS_ID`, on each parameter `#[id]` in
  `plugin/src/params.rs`, and on each enum variant `#[id]`. Never change them.
- A new host parameter goes at the end of `TowerParams`. Renoise and other hosts may store
  automation by the place of a parameter in the list.
- The core keeps the values of the JS: knobs run from 0 to 1, and Base and Beat are indexes. The
  plugin turns its parameters into these values in `TowerParams::to_state`.
- Siren Level departs from the web app on purpose, because the siren was too quiet in a DAW. It
  is a dB parameter up to +12 dB, where 0 dB is the web app at 100%, and its default is the web
  app's 65%.
- `core/tests/defaults.rs` guards against a change of sound that nobody meant to make. It
  compares the engine with `core/tests/fixtures/defaults.f32`. Record the fixture again only when
  the user wants the sound to change, and say so.
- CPU load matters a lot: a high load gives jitters, stalls and static. Measure before and after
  a change with the two programs in the README under "CPU load". The engine takes about 1% of
  one core, and a frame of the window about 2.5% at 30 frames a second, both without a host.
- Every part of the window that has shapes goes through `paint::cached`, which keeps its
  triangles until its key changes. The key must hold everything the drawing reads. Text stays
  outside. Keep the count of triangles low: egui copies all of them on every frame.
- The window draws only while something moves. `process()` wakes it through the repaint
  notifier when a meter has something to show. Do not add a repaint that runs all the time.
- An echo preset is not a parameter and is not saved. A press sets the echo parameters as
  gestures, and a key is lit while the parameters match. A preset never touches the levels, Send,
  Loop, Reverse, Erase, the preamp or the siren. The first preset is the defaults of the plugin.
- The latching keys, the flat keys, the tuner dial and the about dialogue are not in the web
  app. They are built from its parts: the Erase key, the slot of the fader, the unlit switch, the
  meter ticks and the preamp panel. They use only colours of `theme.rs`. Keep it so. Use no name,
  colour or artwork of another product.
- The window sizes everything in the layout unit of the web app, through `theme::pu`. The tower
  is 1290 by 460 units. Do not change the size of the window without the user's yes: every host
  shows it.
- A tip must never get in the way of playing. Every tip goes through `tip_allowed` in
  `plugin/src/view/controls.rs`: no tip shows while a mouse button is down, and after a press
  the tip stays away until the mouse has left the control. A tip waits a full second, set in
  `theme::install`.
- All text that the window shows comes from `plugin/src/i18n/`. A new text goes into every
  language file. The names and value texts of the host parameters stay in English.
- The language is a preference of the user, not a part of a project. It lives in the file that
  `plugin/src/prefs.rs` names. Only the editor reads and writes that file, on the window thread.
  Never save the language in the plugin state.
- The JS times its rhythms with `setTimeout` and `setInterval`, which act between render quanta of
  128 frames. The engine runs those timers once per quantum, in `Engine::tick`.
- `process()` always returns `KeepAlive`. The siren, the drum and the crash make sound with a
  silent input. A host that put the plugin to sleep would not hear a button pressed in the window.

## Facts that the code does not show

- Web Audio scales its square wave so that the overshoot at each step peaks at 1. The flat part
  then sits at 1 / 1.179, which is a steady 1.43 dB.
- Loop is not a feedback of 1. It stops the recording and sends a play head round the last
  stretch of the delay line, so the loop does not decay and Echo Time changes its speed.
- Reverse has two forms. With Loop off, a second play head takes each stretch of one echo time
  and plays it backwards while the next one is recorded, with a fade at each end. With Loop on,
  the play head of the loop runs the other way.
- Sync needs the host tempo, which only `process()` sees. `to_state()` leaves the tempo at
  120 BPM, and `process()` and the editor set it.
- The limiter follows the algorithm in the Web Audio spec. Chrome also adds a look-ahead of a few
  milliseconds. The plugin has no look-ahead.
- The crossover is about half of the work of the engine: 44 filters for each channel and sample.
  `StereoCrossover` runs both channels side by side. A filter adds the part from its past first,
  so a chain of filters does not wait long at each one. Keep both when you touch the filters.
- nice-plug does not flush very small numbers here, because its `unsafe_flush_denormals` feature
  is off. The filters, the echo and the limiter each turn a value too small to hear into zero.
- Renoise has no API for its CPU meter. To measure in Renoise, read the CPU time of each thread
  from `/proc/<pid>/task/*/stat`.
- A debug build aborts the process when `process()` allocates, and that stops the host too. A
  release build does not check. `cargo xtask bundle control-tower` without `--release` makes a
  debug bundle, which finds an allocation that the tests miss.
- On Linux, baseview takes the scale of the window from `Xft.dpi`, but the host asks for the size
  before the window opens. `window_size::TowerWindow` reads `Xft.dpi` too and reports the size
  at that scale. Without it, a host on a desktop at 200 % cuts off half of the tower.
- A link in the about dialogue opens through `ctx.open_url`. `egui-baseview` handles it with the
  `open` crate, so the plugin needs no code of its own for the browser.
- The release build has no signature from an Apple developer certificate. The README gives the
  step that macOS users need, under "Install".
