# Contributing to Control Tower

Fixes, features and new languages are welcome. This file says how to set up, which checks a
change must pass, and how to do the most common tasks.

`README.md` describes the plugin and the layout of the repo. `CLAUDE.md` holds the rules of the
code and the facts that the code does not show. Read it before a larger change. Each module
starts with a comment that says what it does.

## Set up

1. Install [rustup](https://rustup.rs). `rust-toolchain.toml` pins the Rust version, and rustup
   installs it on the first build.
2. On Linux, install the X11 and OpenGL development packages. `.github/workflows/ci.yml` lists
   them for Debian and Ubuntu.
3. Clone the repo and run the tests:

   ```sh
   git clone https://github.com/dac514/talawafm-plugin
   cd talawafm-plugin
   cargo test --workspace
   ```

4. Build the plugin and copy it to your plugin folder. The README gives the commands under
   "Build" and the folders under "Install".

## Working with Claude Code

The repo is ready for [Claude Code](https://claude.com/claude-code). Start `claude` in the root
of the repo.

- Claude reads `CLAUDE.md` at the start of each session. It holds the workflow, the rules and the
  facts that the code does not show.
- `.claude/settings.json` lets Claude run the checks below without a question each time.
- Claude cannot drive a DAW. Test in a host yourself whatever only a host shows: the sound,
  automation, a saved project and the real window.
- When you learn a rule that the next developer needs, add it to `CLAUDE.md` in the same pull
  request.

## The checks

CI runs these three commands on Linux, Windows and macOS. Run them before each commit:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

After a change to the window, draw it offscreen and look at the pictures in `target/ui/`:

```sh
cargo test -p control-tower --test render -- --ignored
```

After a change to the sound engine or to the drawing code, measure the CPU load before and after.
The README gives the two commands under "CPU load". Control Tower always runs at the end of the
chain, so a higher load needs a good reason.

## How to add a language

The text of the window is in `plugin/src/i18n/`, with one file for each language.

1. Copy `plugin/src/i18n/en.rs` to a file named after the two-letter code of your language, for
   example `de.rs`. Translate every text. Keep `{way}` and `{version}` as they are.
2. In `plugin/src/i18n/mod.rs`, add `mod de;`, a variant to `Lang`, and one line each in
   `Lang::ALL`, `Lang::code` and `Lang::strings`. The compiler names every place that you
   missed.
3. Add two scenes for your language to `plugin/tests/render.rs`, next to `default_fr` and
   `about_fr`. Run the render test and check that every label fits under its control.
4. Keep the terms that sound system players say in English if your language does so too. The
   French file keeps Kill and the names of the five ways: Sub, Bass, Mid, High and Tweet.

The fonts hold Latin letters. A language with another script also needs a font, in
`plugin/assets/fonts/` and in `theme::install`.

The names and the value texts of the host parameters stay in English. Hosts store them in
projects and show them in automation lists.

## How to add a text to the window

Add a field to the right struct in `plugin/src/i18n/mod.rs`, then give it a value in every
language file. If you do not speak a language, write the English text there and say so in the
pull request. Add the new field to the list in the tests of `mod.rs`.

## How to add a host parameter

1. Add the parameter at the end of `TowerParams` in `plugin/src/params.rs`, with a new `#[id]`.
   Never change or reuse an `#[id]` that exists, and never move a parameter. Saved projects and
   automation depend on both.
2. Pass its value to the engine in `TowerParams::to_state`.
3. Add a variant to `Control` in `plugin/src/view/mod.rs`, and a line to `with_param!` in
   `plugin/src/editor.rs`.
4. Draw the control in `plugin/src/view/mod.rs`, and give it a tip in every language file.
5. Add the parameter to the table in the README.

## Rules that are easy to break

`CLAUDE.md` has the full list. These three matter most:

- `process()` never allocates, locks or reads files. A debug bundle stops the host when it does,
  so test new audio code with `cargo xtask bundle control-tower` without `--release` first.
- A change of sound must be meant. `core/tests/defaults.rs` fails when the default sound changes.
  Record its fixture again only for a change that you want, and say so in the pull request.
- The window draws only while something moves, and every shape goes through `paint::cached`.

## Pull requests

- Keep one subject in each pull request.
- Say what you changed and why. Say how you tested it, and in which host and system.
- Add a picture for a change to the window.
- Work written with Claude or another AI tool is welcome. Say so in the pull request, and read
  and test the change yourself first.
- Write plain English in code comments, commit messages and docs: short sentences, common words,
  no slang. Many readers are not native speakers.

## Releases

Only a maintainer makes a release. The README gives the steps under "Releases".

## License

Your contribution is under the MIT license, as the rest of the repo.
