//! Measure how much of one CPU core the sound engine needs. Run it with
//! `cargo run --release -p control-tower-core --example cpu`.
//!
//! Each case processes one minute of sound in blocks of 64 frames, as a host with a small buffer
//! does. The load is the processing time over the time of the sound: 1% means that the engine
//! uses a hundredth of one core. A debug build is several times slower than a release build.

use control_tower_core::crash::Sample;
use control_tower_core::{Engine, Sound, State};
use std::time::Instant;

const SECONDS: f64 = 60.0;
const BLOCK: usize = 64;

/// The load of the engine with `state`, at `sample_rate`, in percent of one core.
fn load(sample_rate: f64, state: &State) -> f64 {
    let crash = (0..4).map(|_| Sample { data: vec![0.3; 44100], sample_rate: 44100.0 }).collect();
    let mut engine = Engine::new(sample_rate, crash);
    // Music with some low end and some high end, so every band and the echo have work.
    let tau = std::f64::consts::TAU;
    let music: Vec<f32> = (0..sample_rate as usize)
        .map(|n| {
            let t = n as f64 / sample_rate;
            (0.3 * (tau * 55.0 * t).sin()
                + 0.2 * (tau * 440.0 * t).sin()
                + 0.1 * (tau * 5000.0 * t).sin()) as f32
        })
        .collect();
    let mut left = vec![0.0f32; BLOCK];
    let mut right = vec![0.0f32; BLOCK];
    let blocks = (SECONDS * sample_rate) as usize / BLOCK;
    let start = Instant::now();
    for b in 0..blocks {
        let at = (b * BLOCK) % (music.len() - BLOCK);
        left.copy_from_slice(&music[at..at + BLOCK]);
        right.copy_from_slice(&music[at..at + BLOCK]);
        engine.set_state(state);
        engine.process(&mut [&mut left, &mut right]);
        std::hint::black_box(&left);
    }
    100.0 * start.elapsed().as_secs_f64() / SECONDS
}

fn main() {
    let d = State::default();
    let cases: [(&str, State); 8] = [
        ("the defaults, music only", d),
        ("Send on", State { echo_on: true, ..d }),
        ("Send on, Growl and Sweep", State { echo_on: true, growl: 0.7, sweep: 4, ..d }),
        (
            "Send on, tape deck row in use",
            State {
                echo_on: true,
                drive: 0.6,
                lo_cut: 800.0,
                hi_cut: 6000.0,
                double: true,
                sync: true,
                ..d
            },
        ),
        ("Send on, Reverse", State { echo_on: true, reverse_on: true, ..d }),
        ("Loop", State { loop_on: true, ..d }),
        ("Loop, Reverse and Erase", State { loop_on: true, reverse_on: true, erase_on: true, ..d }),
        (
            "Siren and Drum held, Send on",
            State { echo_on: true, siren_on: true, drum_on: true, sound: Sound::Pulse, ..d },
        ),
    ];
    let build = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("{build} build, blocks of {BLOCK} frames, percent of one core");
    println!("{:<34} {:>9} {:>9}", "case", "48 kHz", "96 kHz");
    for (name, state) in &cases {
        println!("{name:<34} {:>8.2}% {:>8.2}%", load(48000.0, state), load(96000.0, state));
    }
}
