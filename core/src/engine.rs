//! The whole of Control Tower, wired as module 410577 wires it:
//!
//! - The input goes through the crossover. Each band has its level and Kill. Growl adds grit to
//!   Sub and Bass before their levels. The bands meet again and go through Sweep.
//! - The music goes to the output, and through Send into the echo.
//! - The siren and the drum go through a band-pass, then to the output and into the echo.
//! - The Crash goes to the output at 0.85 times the echo Level, and into the echo.
//! - The tape deck row (Drive, Lo Cut, Hi Cut, x2, Sync, Loop and Reverse) acts on the echo. It is not in
//!   the web app, and its defaults leave the sound alone.
//! - Everything meets in the output limiter.
//!
//! [`Engine::set_state`] does what the JS function `R()` does after every change. Building the
//! engine allocates. Processing never does.

use crate::crash::{Crash, Sample};
use crate::crossover::StereoCrossover;
use crate::drum::{self, Drum};
use crate::echo::{self, Echo};
use crate::growl::{self, Curves, Growl};
use crate::limiter::Limiter;
use crate::siren::Siren;
use crate::state::{BEAT_OFF, State, way_gain};
use crate::sweep::Sweep;
use crate::webaudio::{Biquad, Kind, Param, q_db};

/// Web Audio renders in quanta of 128 frames, and the JS timers act between them.
const QUANTUM: u64 = 128;
/// The JS holds `crashOn` for 160 ms after a hit.
const CRASH_HOLD: f64 = 0.16;

/// A value that glides as the JS function `Q()` moves it.
#[derive(Debug, Clone)]
struct Glide {
    param: Param,
    last: Option<f64>,
}

impl Glide {
    fn new(value: f64, sample_rate: f64) -> Self {
        Glide { param: Param::new(value, sample_rate), last: None }
    }

    /// Move to `value` over about `time` seconds, or at once when `time` is 0.
    fn set(&mut self, value: f64, now: f64, time: f64) {
        if time > 0.0 && self.last == Some(value) {
            return;
        }
        self.last = Some(value);
        self.param.cancel_from(now);
        if time == 0.0 {
            self.param.set_value_at(value, now);
        } else {
            self.param.set_target_at(value, now, time / 3.0);
            self.param.set_value_at(value, now + 3.0 * time);
        }
    }
}

pub struct Engine {
    sample_rate: f64,
    /// The engine clock, in samples.
    clock: u64,
    state: State,
    started: bool,
    crossover: StereoCrossover,
    curves: Curves,
    growls: [Growl; 2],
    ways: [Glide; 5],
    sweep: Sweep,
    echo_send: Glide,
    siren_level: Glide,
    siren_send: Glide,
    crash_level: Glide,
    echo: Echo,
    siren_high: Biquad,
    siren_low: Biquad,
    siren: Siren,
    drum: Drum,
    crash: Crash,
    crash_until: Option<f64>,
    limiter: Limiter,
    meters: [f32; 5],
    echo_meter: f32,
}

impl Engine {
    /// `crash` holds the Crash samples.
    pub fn new(sample_rate: f64, crash: Vec<Sample>) -> Self {
        let sr = sample_rate;
        Engine {
            sample_rate: sr,
            clock: 0,
            state: State::default(),
            started: false,
            crossover: StereoCrossover::new(sr),
            curves: Curves::new(),
            growls: [Growl::new(growl::SUB, sr), Growl::new(growl::BASS, sr)],
            ways: std::array::from_fn(|_| Glide::new(1.0, sr)),
            sweep: Sweep::new(sr),
            echo_send: Glide::new(0.0, sr),
            siren_level: Glide::new(0.0, sr),
            siren_send: Glide::new(0.0, sr),
            crash_level: Glide::new(0.0, sr),
            echo: Echo::new(sr),
            siren_high: Biquad::new(Kind::Highpass, 106.0, q_db(1.0 / 3.0), sr),
            siren_low: Biquad::new(Kind::Lowpass, 7000.0, -3.0, sr),
            siren: Siren::new(sr),
            drum: Drum::new(sr, 0x5eed_d2a3),
            crash: Crash::new(crash, sr, 0xc2a5_4001),
            crash_until: None,
            limiter: Limiter::new(sr),
            meters: [0.0; 5],
            echo_meter: 0.0,
        }
    }

    fn now(&self) -> f64 {
        self.clock as f64 / self.sample_rate
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Apply the controls. A Crash hit fires when `crash` turns on.
    pub fn set_state(&mut self, state: &State) {
        if self.started && *state == self.state {
            return;
        }
        let now = self.now();
        if state.crash && !self.state.crash {
            self.crash_until = Some(now + CRASH_HOLD);
            self.crash.strike();
        }
        self.state = *state;
        self.started = true;
        self.refresh(now);
    }

    /// The JS function `R()`: hand every control to the parts that use it.
    fn refresh(&mut self, now: f64) {
        let s = self.state;
        let crash_on = self.crash_until.is_some();
        for (b, way) in self.ways.iter_mut().enumerate() {
            way.set(way_gain(s.levels[b], s.killed[b]), now, 0.03);
        }
        for g in &mut self.growls {
            g.update(s.growl, now);
        }
        self.sweep.update(s.sweep, now);
        self.echo_send.set(if s.echo_on { 1.25 * s.echo_send } else { 0.0 }, now, 0.05);
        self.siren_level.set(1.25 * s.siren_level, now, 0.05);
        self.siren_send.set(s.siren_send, now, 0.05);
        self.crash_level.set(0.85 * s.echo_level, now, if crash_on { 0.0 } else { 0.05 });
        self.echo.update(
            echo::Settings {
                seconds: s.echo_seconds(),
                repeat: s.repeat,
                level: s.echo_level,
                erase: s.erase_on,
                // A loop holds the echo too, so the fade of 8 seconds does not start.
                held: s.echo_on || s.siren_on || s.drum_on || crash_on || s.loop_on,
                drive: s.drive,
                lo_cut: s.lo_cut,
                hi_cut: s.echo_hi_cut(),
                looping: s.loop_on,
                reverse: s.reverse_on,
            },
            now,
        );
        let speed = if s.beat < BEAT_OFF { (s.beat + 1) as f64 / 3.0 } else { 0.0 };
        self.drum.update(
            drum::Settings { tone: 0.25 + 0.75 * s.base as f64 / 3.0, speed, held: s.drum_on },
            now,
        );
        self.siren.update(s.siren_on, s.sound, s.base, s.beat, now);
    }

    /// The JS timers, once per render quantum.
    fn tick(&mut self, now: f64) {
        if let Some(t) = self.crash_until
            && now >= t
        {
            self.crash_until = None;
            self.refresh(now);
        }
        self.drum.tick(now);
    }

    /// Process one block in place. One channel is mono, two are stereo. More are left alone.
    #[allow(clippy::needless_range_loop, reason = "the channels are read and written by sample")]
    pub fn process(&mut self, channels: &mut [&mut [f32]]) {
        if !self.started {
            let s = self.state;
            self.set_state(&s);
        }
        let nch = channels.len().min(2);
        if nch == 0 {
            return;
        }
        let len = channels[..nch].iter().map(|c| c.len()).min().unwrap_or(0);
        let mix = 1.0 / nch as f64;
        for i in 0..len {
            let now = self.now();
            if self.clock.is_multiple_of(QUANTUM) {
                self.tick(now);
            }
            // The crossover takes both channels at once. A mono input leaves the second one
            // silent, and nothing reads it.
            let mut input = [0.0; 2];
            for ch in 0..nch {
                input[ch] = channels[ch][i] as f64;
            }
            let split = self.crossover.process(input);
            let mut bands = [[0.0; 5]; 2];
            for (b, band) in split.iter().enumerate() {
                for ch in 0..nch {
                    bands[ch][b] = band[ch];
                    self.meters[b] = self.meters[b].max(band[ch].abs() as f32);
                }
            }
            // Growl hears the band in mono, and its grit goes to both channels.
            let sub = (bands[0][0] + bands[1][0]) * mix;
            let bass = (bands[0][1] + bands[1][1]) * mix;
            let grit = [
                self.growls[0].process(&self.curves, sub, now),
                self.growls[1].process(&self.curves, bass, now),
            ];
            let gains = std::array::from_fn::<f64, 5, _>(|b| self.ways[b].param.next(now));
            let mut music = [0.0; 2];
            for ch in 0..nch {
                for b in 0..5 {
                    let g = if b < 2 { grit[b] } else { 0.0 };
                    music[ch] += (bands[ch][b] + g) * gains[b];
                }
            }
            self.sweep.process(&mut music, nch, now);
            let mono = (music[0] + music[1]) * mix;

            let source = self.siren.process(now) + self.drum.process(now);
            let siren = self.siren_low.process(self.siren_high.process(source))
                * self.siren_level.param.next(now);
            let crash = self.crash.process();
            let echo_in = self.echo_send.param.next(now) * mono
                + siren * self.siren_send.param.next(now)
                + 0.2 * crash;
            let echo = self.echo.process(echo_in, now);
            self.echo_meter = self.echo_meter.max(echo.abs() as f32);
            let extra = echo + siren + crash * self.crash_level.param.next(now);

            let mut out = [music[0] + extra, music[1] + extra];
            self.limiter.process(&mut out, nch);
            for ch in 0..nch {
                channels[ch][i] = out[ch] as f32;
            }
            self.clock += 1;
        }
    }

    /// The peak of each band since the last call, before the band levels.
    pub fn take_meters(&mut self) -> [f32; 5] {
        std::mem::take(&mut self.meters)
    }

    /// The peak of the echo since the last call, after its Level.
    pub fn take_echo_meter(&mut self) -> f32 {
        std::mem::take(&mut self.echo_meter)
    }

    /// The length of the tape loop in seconds, while Loop is on.
    pub fn loop_seconds(&self) -> Option<f64> {
        self.echo.loop_seconds()
    }

    /// Stop every sound, and clear the filters and the echo.
    pub fn reset(&mut self) {
        self.crossover.reset();
        self.growls.iter_mut().for_each(Growl::reset);
        self.sweep.reset();
        self.echo.reset();
        self.siren_high.reset();
        self.siren_low.reset();
        self.siren.reset();
        self.drum.reset();
        self.crash.reset();
        self.limiter.reset();
        self.crash_until = None;
        self.state.siren_on = false;
        self.state.drum_on = false;
        self.started = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 48000.0;

    fn sine(freq: f64, len: usize) -> Vec<f32> {
        (0..len)
            .map(|n| (0.25 * (std::f64::consts::TAU * freq * n as f64 / SR).sin()) as f32)
            .collect()
    }

    fn peak(v: &[f32]) -> f32 {
        v.iter().fold(0.0, |m, x| m.max(x.abs()))
    }

    #[test]
    fn at_the_defaults_the_music_passes_unchanged_in_level() {
        let mut e = Engine::new(SR, Vec::new());
        let mut l = sine(1000.0, 48000);
        let mut r = l.clone();
        e.process(&mut [&mut l, &mut r]);
        let p = peak(&l[24000..]);
        assert!((p - 0.25).abs() < 0.01, "{p}");
    }

    #[test]
    fn a_kill_removes_its_band() {
        let mut e = Engine::new(SR, Vec::new());
        let mut s = State::default();
        s.killed[0] = true;
        e.set_state(&s);
        let mut l = sine(40.0, 48000);
        e.process(&mut [&mut l]);
        let p = peak(&l[24000..]);
        assert!(p < 0.25 * 0.01, "Sub killed still passes {p}");
    }

    #[test]
    fn the_siren_sounds_with_a_silent_input() {
        let mut e = Engine::new(SR, Vec::new());
        e.set_state(&State { siren_on: true, ..State::default() });
        let mut l = vec![0.0f32; 24000];
        let mut r = l.clone();
        e.process(&mut [&mut l, &mut r]);
        assert!(peak(&l) > 0.05);
    }
}
