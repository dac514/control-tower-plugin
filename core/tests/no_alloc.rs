//! The engine must never allocate while it processes, because the host calls it on the audio
//! thread. This test counts allocations while every control changes and every sound plays.

use control_tower_core::crash::Sample;
use control_tower_core::{Engine, Sound, State};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.with(Cell::get) {
            COUNT.with(|c| c.set(c.get() + 1));
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

#[test]
fn processing_never_allocates() {
    let sr = 48000.0;
    let crash = (0..4).map(|_| Sample { data: vec![0.3; 44100], sample_rate: 44100.0 }).collect();
    let mut engine = Engine::new(sr, crash);
    let mut left = vec![0.1f32; 512];
    let mut right = vec![-0.1f32; 512];
    let states = [
        State::default(),
        State { siren_on: true, echo_on: true, growl: 0.8, sweep: 4, ..State::default() },
        State { siren_on: true, sound: Sound::Pulse, beat: 2, crash: true, ..State::default() },
        State { drum_on: true, erase_on: true, killed: [true; 5], ..State::default() },
        State { drum_on: true, sound: Sound::Fall, beat: 3, repeat: 1.0, ..State::default() },
        State { growl: 0.0, sweep: 10, time: 0.1, ..State::default() },
        // The tape deck row.
        State { echo_on: true, drive: 1.0, lo_cut: 900.0, hi_cut: 2000.0, ..State::default() },
        State {
            echo_on: true,
            double: true,
            sync: true,
            note: 10,
            tempo: 70.0,
            ..State::default()
        },
        State { loop_on: true, sync: true, note: 2, tempo: 174.0, ..State::default() },
        State { loop_on: true, erase_on: true, double: true, ..State::default() },
        State { echo_on: true, reverse_on: true, repeat: 0.9, ..State::default() },
        State { loop_on: true, reverse_on: true, erase_on: true, ..State::default() },
        State { reverse_on: true, sync: true, note: 0, tempo: 200.0, ..State::default() },
    ];

    COUNTING.with(|c| c.set(true));
    for round in 0..400 {
        engine.set_state(&states[round % states.len()]);
        engine.process(&mut [&mut left, &mut right]);
        let _ = engine.take_meters();
        let _ = engine.take_echo_meter();
    }
    COUNTING.with(|c| c.set(false));

    assert_eq!(COUNT.with(Cell::get), 0, "the engine allocated while it processed");
}
