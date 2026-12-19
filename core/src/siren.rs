//! The siren (module 653726): a square wave through a 4.2 kHz low-pass. Its four shapes move the
//! pitch between two notes, or gate it for Pulse. Base picks one of four pairs of notes. Beat sets
//! the rate: 1.5, 3.3 or 7.2 moves a second, or Off.
//!
//! The JS schedules the moves up to 6 seconds ahead. The port makes each move when its time
//! comes, at the same times.

use crate::state::{BEAT_OFF, Sound};
use crate::webaudio::{Biquad, Kind, Param, Phase, square};

/// The two notes of each Base.
const PITCHES: [[f64; 2]; 4] = [[338.0, 442.0], [381.0, 608.0], [471.0, 980.0], [544.0, 1302.0]];
/// The moves a second of each Beat.
pub const RATES: [f64; 3] = [1.5, 3.3, 7.2];
/// The JS stops the oscillator 32 ms after the siren is let go.
const STOP_AFTER: f64 = 0.032;

/// The low and high note of a shape and a Base.
fn notes(sound: Sound, base: usize) -> (f64, f64) {
    let [c, e] = PITCHES[base.min(3)];
    match sound {
        Sound::TwoTone => (c, e),
        Sound::Pulse => (1.145 * e, 1.145 * e),
        _ => (0.3 * c, e),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    sound: Sound,
    base: usize,
    beat: usize,
}

/// One siren voice: from a press to 32 ms after its release.
#[derive(Debug, Clone)]
struct Voice {
    phase: Phase,
    low: Biquad,
    freq: Param,
    gate: Param,
    out: Param,
    shape: Option<Shape>,
    /// The time of the first move, and how many moves have been made since.
    start: f64,
    moves: u64,
    /// With Beat off, the one move has been made.
    off_done: bool,
    started: bool,
    stop_at: f64,
    sample_rate: f64,
}

impl Voice {
    fn new(sample_rate: f64) -> Self {
        let p = |v| Param::new(v, sample_rate);
        Voice {
            phase: Phase::default(),
            // The node's default Q of 1, which is in dB for a low-pass.
            low: Biquad::new(Kind::Lowpass, 4200.0, 1.0, sample_rate),
            freq: p(PITCHES[0][0]),
            gate: p(1.0),
            out: p(0.0),
            shape: None,
            start: 0.0,
            moves: 0,
            off_done: false,
            started: false,
            stop_at: f64::INFINITY,
            sample_rate,
        }
    }

    fn update(&mut self, shape: Shape, now: f64) {
        if self.shape == Some(shape) {
            return;
        }
        let (low, high) = notes(shape.sound, shape.base);
        self.shape = Some(shape);
        self.off_done = false;
        self.moves = 0;
        self.start = now;
        self.freq.cancel_from(now);
        self.gate.cancel_from(now);
        self.gate.set_target_at(1.0, now, 9e-4);
        if shape.sound == Sound::Pulse {
            self.freq.set_target_at(high, now, 4e-4);
        } else if !self.started {
            self.freq.set_value_at(if shape.sound == Sound::Fall { high } else { low }, now);
        }
        self.schedule(now);
        if !self.started {
            self.started = true;
            self.out.set_target_at(0.12, now, 0.004);
        }
    }

    /// Make the moves whose time has come.
    fn schedule(&mut self, now: f64) {
        let Some(shape) = self.shape else { return };
        let (low, high) = notes(shape.sound, shape.base);
        if shape.beat >= BEAT_OFF {
            if self.off_done {
                return;
            }
            self.off_done = true;
            let p = self.start;
            match shape.sound {
                Sound::TwoTone => self.freq.set_target_at(0.82 * low, p, 0.09),
                Sound::Fall => {
                    self.freq.set_target_at(high, p, 4e-4);
                    self.freq.set_target_at(low, p + 0.004, 2.65);
                }
                _ => self.freq.set_target_at(1.145 * PITCHES[shape.base.min(3)][1], p, 0.09),
            }
            return;
        }
        let rate = RATES[shape.beat];
        loop {
            let a = self.start + self.moves as f64 / rate;
            if a > now {
                break;
            }
            let d = a + 0.5 / rate;
            match shape.sound {
                Sound::Wail => {
                    self.freq.set_target_at(high, a, 0.09);
                    self.freq.set_target_at(low, d, 0.36);
                }
                Sound::TwoTone => {
                    self.freq.set_target_at(high, a, 4e-4);
                    self.freq.set_target_at(low, d, 4e-4);
                }
                Sound::Fall => {
                    self.freq.set_target_at(high, a, 4e-4);
                    self.freq.set_target_at(low, a + 0.004, 0.36);
                }
                Sound::Pulse => {
                    self.gate.set_target_at(1.0, a, 9e-4);
                    self.gate.set_target_at(0.0, d, 9e-4);
                }
            }
            self.moves += 1;
        }
    }

    fn cut(&mut self, now: f64) {
        self.out.cancel_from(now);
        self.out.set_target_at(0.0, now, 0.004);
        self.stop_at = now + STOP_AFTER;
    }

    #[inline]
    fn process(&mut self, now: f64) -> f64 {
        self.schedule(now);
        let freq = self.freq.next(now);
        let y = square(self.phase.value, freq / self.sample_rate);
        self.phase.advance(freq, self.sample_rate);
        self.low.process(y) * self.gate.next(now) * self.out.next(now)
    }
}

#[derive(Debug, Clone)]
pub struct Siren {
    /// Two voices, so a fresh press can start while the last one fades.
    voices: [Option<Voice>; 2],
    /// The voice that sounds while the button is held.
    held: Option<usize>,
    sample_rate: f64,
}

impl Siren {
    pub fn new(sample_rate: f64) -> Self {
        Siren { voices: [None, None], held: None, sample_rate }
    }

    pub fn update(&mut self, on: bool, sound: Sound, base: usize, beat: usize, now: f64) {
        if !on {
            if let Some(i) = self.held.take()
                && let Some(v) = &mut self.voices[i]
            {
                v.cut(now);
            }
            return;
        }
        let i = match self.held {
            Some(i) => i,
            None => {
                let i = self.voices.iter().position(Option::is_none).unwrap_or(0);
                // A fresh voice. `Voice::new` builds no buffers, so this does not allocate.
                self.voices[i] = Some(Voice::new(self.sample_rate));
                self.held = Some(i);
                i
            }
        };
        if let Some(v) = &mut self.voices[i] {
            v.update(Shape { sound, base, beat }, now);
        }
    }

    /// The siren sounds, or is still fading.
    pub fn is_sounding(&self) -> bool {
        self.voices.iter().any(Option::is_some)
    }

    #[inline]
    pub fn process(&mut self, now: f64) -> f64 {
        let mut y = 0.0;
        for slot in &mut self.voices {
            if let Some(v) = slot {
                if now >= v.stop_at {
                    *slot = None;
                    continue;
                }
                y += v.process(now);
            }
        }
        y
    }

    pub fn reset(&mut self) {
        self.voices = [None, None];
        self.held = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 48000.0;

    /// The pitch over the first second, from the gaps between rising zero crossings.
    fn pitches(sound: Sound, base: usize, beat: usize) -> Vec<f64> {
        let mut s = Siren::new(SR);
        s.update(true, sound, base, beat, 0.0);
        let mut last = 0.0;
        let mut cross = Vec::new();
        for n in 0..(SR as usize) {
            let y = s.process(n as f64 / SR);
            if last <= 0.0 && y > 0.0 {
                cross.push(n);
            }
            last = y;
        }
        cross.windows(2).map(|w| SR / (w[1] - w[0]) as f64).collect()
    }

    #[test]
    fn two_tone_moves_between_its_notes() {
        let p = pitches(Sound::TwoTone, 0, 0);
        let max = p.iter().cloned().fold(0.0, f64::max);
        let min = p.iter().cloned().fold(f64::INFINITY, f64::min);
        assert!((max - 442.0).abs() < 15.0, "high note {max}");
        assert!((min - 338.0).abs() < 15.0, "low note {min}");
    }

    #[test]
    fn let_go_it_stops() {
        let mut s = Siren::new(SR);
        s.update(true, Sound::Wail, 1, 1, 0.0);
        for n in 0..4800 {
            s.process(n as f64 / SR);
        }
        s.update(false, Sound::Wail, 1, 1, 0.1);
        for n in 4800..9600 {
            s.process(n as f64 / SR);
        }
        assert!(!s.is_sounding());
    }
}
