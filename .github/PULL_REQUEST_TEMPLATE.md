## What changes

<!-- Say what you changed and why, in a few plain sentences. -->

## How it was tested

<!-- Name the host, the system and the plugin format. Add a picture for a change to the window. -->

## Checklist

- [ ] `cargo fmt --all --check` passes.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes.
- [ ] `cargo test --workspace` passes.
- [ ] For a change to the window: I ran the render test and looked at the pictures in `target/ui/`.
- [ ] For a new text: every file in `plugin/src/i18n/` has it.
- [ ] For a change to the engine or to the drawing code: I measured the CPU load before and after.
- [ ] No parameter `#[id]` changed, and a new parameter is at the end of `TowerParams`.
- [ ] If I used Claude or another AI tool, I say so above, and I read and tested the change.
