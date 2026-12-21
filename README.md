# Control Tower plugin

Control Tower is a dub sound system mixer for your DAW: a preamp with five kills, an echo with a
tape deck row, a siren, a drum and a spring reverb crash. It is an audio effect in the CLAP and
VST3 formats, for Linux, Windows and macOS.

Inspired by Control Tower, the mixer of the radio on [Talawa.fm](https://talawa.fm). Talawa.fm
lists roots, dub and sound system dances and sessions around the world.

The plugin is written in Rust with [nice-plug](https://codeberg.org/RustAudio/nice-plug).

[Download the latest release](https://github.com/dac514/talawafm-plugin/releases/latest), then
see [Install](#install).

![The Control Tower window](docs/images/window.png)

## What it does

Put Control Tower at the end of a sound chain, for example on the master track. Every control is
a host parameter, so you can map it to a controller, automate it and record it.

**Preamp**

- **Sub, Bass, Mid, High and Tweet** are five parts of the sound, from lowest to highest. The
  splits are at 90, 200, 1200 and 6000 Hz. Each knob turns its part up or down by up to 12 dB. The
  marks around a knob show how loud that part is.
- **Kill** cuts one part, and a second tap brings it back. Hold it to cut the part only while you
  hold.
- **Growl** adds grit to Sub and Bass.
- **Sweep** cuts the low end in steps, from 70 Hz up to 7.5 kHz. All the way left is off.

**Echo**

- **Echo** sets how much of the music goes into the echo while **Send** is on. Tap Send to turn it
  on or off. Hold it to catch one word: the echo rings out when you let go.
- **Repeat** sets how long the echo keeps going. At the very top, the echo feeds itself.
- **Echo Time** sets the gap between repeats, from 40 to 420 ms. Move it while the echo rings,
  and the pitch bends.
- **Level** sets how loud the echo and the crash are.
- **Erase** wipes the repeats while it is held.
- **Crash** plays one hit of spring reverb.

When nothing feeds the echo, it rings out and fades after about 8 seconds.

**Tape deck row**

This row belongs to the echo. It takes its ideas from the bucket-brigade delay units of the
1970s.

- **Drive** pushes the sound harder into the echo, by up to 18 dB. The echo comes back louder and
  dirtier.
- **Lo Cut** and **Hi Cut** set the two filters of the echo loop. Each repeat passes them again.
  Lo Cut runs from 40 Hz to 2 kHz, and Hi Cut from 500 Hz to 12 kHz.
  - Turn Lo Cut up, to 500 Hz or more, for the dub echo: every repeat loses more of its low end,
    so the echo climbs and gets thinner as it goes.
  - Turn Hi Cut down for a dull echo that sinks behind the music.
- **x2** doubles the echo time, up to 840 ms. The echo also gets darker, because the Hi Cut
  frequency is halved.
- **Sync** takes the echo time from the tempo of the host. The Echo Time fader then picks a note,
  from 1/32 to 1/2. T is a triplet and D is a dotted note. The echo time stops at 4 seconds, so
  1/2 with x2 stays on the beat down to 60 BPM.
- **Loop** holds what is in the echo, like a tape loop. Tap it to turn it on or off, or hold it
  to loop only while you hold.
  - While Loop is on, no new sound enters the echo, and Repeat has no effect.
  - Echo Time and x2 change the speed of the loop. Twice the time plays it one octave lower.
  - Erase wipes the part of the loop that plays while you hold it. Hold it for one full turn to
    empty the loop.
  - When Loop turns off, the sound becomes a normal echo again and fades.
- **Reverse** plays the echo backwards. Tap it to turn it on or off, or hold it to reverse only
  while you hold.
  - The echo takes each stretch of one echo time and plays it from its end, one stretch later.
    With Repeat up, each pass turns the sound round again.
  - With Loop on, the loop runs the other way. The play head slows down, stops and turns, as a
    tape does.
  - In Reverse, a move of Echo Time does not bend the pitch. The new time starts with the next
    stretch.
- The **dial** reads like a radio tuner. A red pointer shows the real echo time on a scale from
  40 ms to 4 s, and the readout at the top left gives its value.
  - Free time and Sync are its two bands. The ms scale is lit in free time, and the notes are lit
    with Sync. The notes stand where the tempo and x2 put them, and the chosen note is green.
  - A lit rail with an end stop at each end shows how far the fader reaches. In free time that
    is 40 to 420 ms, or 80 to 840 ms with x2.
  - A note longer than 4 s pins the pointer at the end. The end stop and the readout turn red,
    because the echo is cut to 4 s.
  - While Loop is on, a faint red mark stays at the length of the tape. The pointer shows how
    long one pass of the loop lasts.
  - The row of ticks shows how loud the echo is.

**Presets**

The keys under the tape deck row set the echo to a sound to start from. A key is lit while the
echo is still set that way. Hold the mouse over a key to read what it does.

| preset | what it is |
|---|---|
| Original | the plain echo: each repeat is a little darker |
| Thin | the dub echo: every repeat loses more low end and climbs |
| Grit | loud and dirty |
| Radio | a narrow band that gets narrower |
| Slap | one short, bright repeat |
| Dark | long, slow and dull |
| Triplet | repeats that roll against the beat |
| Wash | the echo hangs on and turns to a dirty wash |

A preset sets Repeat, Echo Time or the note, Sync, x2, Drive, Lo Cut and Hi Cut. It leaves the
levels, Send, Loop and Reverse alone. For a harder sound, start from Thin or Wash, then turn up Repeat,
Drive and the Echo knob of the preamp.

Two things to know:

- The note is its own parameter, Echo Note. A controller that is mapped to Echo Time does nothing
  while Sync is on.
- A project saved with Loop on opens with an empty loop, so the echo is silent until Loop turns
  off.

**Siren and Drum**

- **Siren** sounds the siren while it is held. **Mode** sets its shape: Wail, Pulse, Two Tone or
  Fall.
- **Drum** gives one hit when tapped, and rolls when held.
- **Base** picks one of four pitches for the siren and the drum.
- **Beat** sets how fast the siren moves: 1, 2 or 3. Off holds one note, and Fall sinks once. Off
  also stops the wobble of the drum.
- **Level** sets how loud the siren and the drum are. Turn it up to +12 dB to put the siren on
  top of a full mix. **Echo** sets how much of them goes into the echo.

The siren, the drum and the crash make sound even when the input is silent, so the plugin always
keeps running.

**Tips, the about dialogue and languages**

- Hold the mouse over a control to read its name, its value and what it does.
- The **i** key at the end of the preset strip opens the about dialogue. It links to Talawa.fm
  and to this repo.
- The about dialogue also sets the language of the window: English or French. The plugin keeps
  the choice for all your projects. On first use, it follows the language of your system.
- The names of the host parameters stay in English in every language.

![The about dialogue](docs/images/about.png)

### The host parameters

| parameter | range | default |
|---|---|---|
| Sub, Bass, Mid, High, Tweet | -12 to +12 dB | 0 dB |
| Kill Sub ... Kill Tweet | on or off | off |
| Growl | 0 to 100% | 0% |
| Sweep | Off, 70 Hz ... 7.5 kHz | Off |
| Echo | 0 to 100% | 80% |
| Send | on or off | off |
| Repeat | 0 to 100% | 60% |
| Echo Time | 40 to 420 ms | 333 ms |
| Erase | on while held | off |
| Echo Level | 0 to 100% | 58% |
| Crash | a hit each time it turns on | off |
| Base | 1 to 4 | 2 |
| Siren Mode | Wail, Pulse, Two Tone, Fall | Wail |
| Beat | 1, 2, 3, Off | 2 |
| Siren Level | Off, -40 to +12 dB | -3.7 dB |
| Siren Echo | 0 to 100% | 60% |
| Siren | on while held | off |
| Drum | on while held | off |
| Echo Drive | 0 to 100% | 0% |
| Echo Lo Cut | 40 Hz to 2 kHz | 150 Hz |
| Echo Hi Cut | 500 Hz to 12 kHz | 4.8 kHz |
| Echo x2 | on or off | off |
| Echo Sync | on or off | off |
| Echo Note | 1/32 to 1/2 | 1/8 D |
| Echo Loop | on or off | off |
| Echo Reverse | on or off | off |

## Install

Download the zip for your system from the
[Releases page](https://github.com/dac514/talawafm-plugin/releases/latest). Each zip holds
`control-tower.clap` and `control-tower.vst3`. Use the format your DAW loads. Put the file or
folder in the plugin folder of your system, then rescan the plugins in your DAW.

| system | CLAP folder | VST3 folder |
|---|---|---|
| Linux | `~/.clap/` | `~/.vst3/` |
| Windows | `C:\Program Files\Common Files\CLAP\` | `C:\Program Files\Common Files\VST3\` |
| macOS | `~/Library/Audio/Plug-Ins/CLAP/` | `~/Library/Audio/Plug-Ins/VST3/` |

### macOS: one extra step

The plugin has no signature from an Apple developer certificate. macOS marks every file that
comes from the internet, and it refuses to load a marked plugin without such a signature. The DAW
then says that the plugin cannot be opened, or it does not list the plugin at all.

Use one of these three ways. Repeat it after each download of a new version.

**1. Remove the mark in Terminal.** This is the quickest way. Copy the plugin to its folder, then
run these two lines in *Terminal*. They change nothing else on your Mac. Terminal prints nothing
when they work.

```sh
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/CLAP/control-tower.clap
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/control-tower.vst3
```

Run only the line of the format that you installed. Then rescan the plugins in your DAW.

**2. Allow the plugin in System Settings.** Let the DAW scan the plugin once, so that macOS
blocks it. Open *System Settings*, then *Privacy & Security*, and scroll down to *Security*. Click
*Allow Anyway* beside the message about Control Tower. Rescan in the DAW, and choose *Open* when
macOS asks once more.

**3. Build the plugin yourself.** A plugin built on your own Mac carries no mark. See
[Build](#build).

The release build works on Apple Silicon and on Intel Macs. It carries an ad hoc signature, which
Apple Silicon needs to run any code. That signature does not replace the step above.

## Build

Rust 1.95 or newer is needed. `rust-toolchain.toml` pins it, so rustup installs it on the first
build. On Linux, the window needs the X11 and OpenGL development packages (see
`.github/workflows/ci.yml` for the list on Debian and Ubuntu).

```sh
cargo test --workspace
cargo xtask bundle control-tower --release
```

The bundles are `target/bundled/control-tower.clap` and `target/bundled/control-tower.vst3`. On
macOS, `cargo xtask bundle-universal control-tower --release` builds bundles for both kinds of Mac.

Without `--release`, the command makes a debug bundle. A debug bundle stops the host if the plugin
ever allocates memory on the audio thread. Use it for the first test in a new host.

To install a new build on Linux while a host runs, copy it next to the old one, then move it over
the old one. The move replaces the file in one step, so the host never reads half a file:

```sh
mkdir -p ~/.clap ~/.vst3
cp target/bundled/control-tower.clap ~/.clap/.control-tower.clap.new
mv -f ~/.clap/.control-tower.clap.new ~/.clap/control-tower.clap
rm -rf ~/.vst3/control-tower.vst3
cp -r target/bundled/control-tower.vst3 ~/.vst3/
```

### Layout

| path | what it is |
|---|---|
| `core/` | `control-tower-core`: the sound engine, with no plugin code |
| `core/src/webaudio/` | the building blocks, which follow the nodes of the Web Audio API: biquad, IIR filter, wave shaper, delay, oscillators, and the timeline of `AudioParam` |
| `core/src/engine.rs` | wires the parts together |
| `core/tests/defaults.rs` | checks that the default sound has not changed by accident |
| `core/examples/cpu.rs` | measures the CPU load of the sound engine |
| `core/tests/no_alloc.rs` | checks that processing never allocates |
| `plugin/` | the CLAP and VST3 plugin |
| `plugin/src/params.rs` | the host parameters |
| `plugin/src/presets.rs` | the echo presets |
| `plugin/src/i18n/` | the text of the window, one file for each language |
| `plugin/src/prefs.rs` | the preference file of the user, which holds the language |
| `plugin/src/view/` | the window, drawn with egui |
| `plugin/src/view/about.rs` | the about dialogue |
| `plugin/src/editor.rs` | connects the window to the host parameters |
| `plugin/tests/render.rs` | draws the window offscreen into `target/ui/*.png` |
| `plugin/examples/window_cpu.rs` | measures the CPU load of one frame of the window |
| `plugin/assets/crash/` | the four Crash samples |
| `plugin/assets/fonts/` | Archivo, the font of the window, under the SIL Open Font License (`OFL.txt`) |
| `plugin/assets/logo/` | the Talawa.fm logo of the about dialogue |
| `xtask/` | `cargo xtask bundle`, the nice-plug bundler |

### Looking at the window without a host

`cargo test -p control-tower --test render -- --ignored` draws the window offscreen and saves PNG
files in `target/ui/`. It needs a GPU adapter or a software Vulkan driver.

### The sound regression test

`core/tests/defaults.rs` compares the engine with a recording of its own output, sample by
sample. It catches a change of sound that nobody meant to make, for example in a speed-up. When
the sound is meant to change, record the fixture again:

```sh
cargo test -p control-tower-core --test defaults -- --ignored
```

### CPU load

Control Tower sits at the end of the chain and always runs, so its CPU load matters. Two
programs measure it without a host:

```sh
cargo run --release -p control-tower-core --example cpu
cargo run --release -p control-tower --example window_cpu
```

The first one gives the load of the sound engine: about 1% of one core at 48 kHz, and a little
more while the echo or the siren sounds. The second one gives the load of one frame of the
window: about 2.5% of one core while the meters move, at 30 frames a second. The window draws
nothing while nothing moves.

Use a release build for real work. A debug build is slower and stops the host when it finds a
fault.

### Releases

Push a tag `vX.Y.Z` that matches the version in `plugin/Cargo.toml`. The release workflow builds
the Linux, Windows and macOS bundles. It attaches one zip for each system and a file of SHA-256
sums to a GitHub release. The text at the top of each release comes from
`.github/release-notes.md`.

## Contribute

Fixes, features and new languages are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says how to set
up, which checks to run and how to add a language. `CLAUDE.md` holds the rules of the code, for
people and for Claude Code.

## License

Control Tower is under the MIT license, see `LICENSE`. The bundled Archivo fonts are under the SIL
Open Font License 1.1, see `plugin/assets/fonts/OFL.txt`.
