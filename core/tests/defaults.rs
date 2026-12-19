//! A guard against a change of sound that nobody meant to make. `fixtures/defaults.f32` holds the
//! output of the engine for one fixed case: the defaults, Send on for half a second, and a
//! burst of two tones. This test compares the engine with it, sample by sample.
//!
//! The fixture was first recorded on 2026-12-19, before the echo gained its tape deck row. So it
//! also shows that the row, at its defaults, left the sound alone.
//!
//! When the test fails after a change that was not meant to touch the sound, fix the code. When
//! the sound was meant to change, record the fixture again:
//! `cargo test -p control-tower-core --test defaults -- --ignored`.

use control_tower_core::{Engine, State};

const SR: f64 = 48000.0;
const SECONDS: f64 = 1.5;

fn fixture() -> String {
    format!("{}/tests/fixtures/defaults.f32", env!("CARGO_MANIFEST_DIR"))
}

/// The case: the defaults, Send on for half a second, and a burst of two tones for 100 ms.
fn render() -> Vec<f32> {
    let mut engine = Engine::new(SR, Vec::new());
    let len = (SECONDS * SR) as usize;
    let mut out: Vec<f32> = (0..len)
        .map(|n| {
            let t = n as f64 / SR;
            if t < 0.1 {
                let tau = std::f64::consts::TAU;
                (0.3 * (tau * 220.0 * t).sin() + 0.2 * (tau * 1500.0 * t).sin()) as f32
            } else {
                0.0
            }
        })
        .collect();
    for (i, block) in out.chunks_mut(128).enumerate() {
        let send = (i * 128) as f64 / SR < 0.5;
        engine.set_state(&State { echo_on: send, ..State::default() });
        engine.process(&mut [block]);
    }
    out
}

#[test]
fn the_default_sound_has_not_changed() {
    let bytes = std::fs::read(fixture()).unwrap_or_else(|e| panic!("{}: {e}", fixture()));
    let want: Vec<f32> =
        bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    let got = render();
    assert_eq!(got.len(), want.len());
    let echo = &want[(0.3 * SR) as usize..];
    assert!(echo.iter().any(|v| v.abs() > 0.01), "the fixture holds no echo");
    let worst = got.iter().zip(&want).fold(0.0f32, |m, (g, w)| m.max((g - w).abs()));
    assert!(worst < 1e-6, "the output moved by {worst}");
}

/// Writes the fixture again, from the engine as it is now.
#[test]
#[ignore = "run it by hand, and only when the sound was meant to change"]
fn record_the_fixture() {
    let bytes: Vec<u8> = render().iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::create_dir_all(std::path::Path::new(&fixture()).parent().unwrap()).unwrap();
    std::fs::write(fixture(), bytes).unwrap();
}
