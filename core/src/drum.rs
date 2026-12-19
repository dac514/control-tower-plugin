//! The drum (module 653726): a sine whose pitch falls fast after each hit, through a soft curve,
//! with a short click of filtered noise. A tap gives one hit. Held, it rolls. Base sets the pitch
//! of the hit, and Beat sets the speed of a wobble in the pitch.
//!
//! The JS times the roll with `setTimeout`, so each hit lands on a render quantum. The engine
//! calls [`Drum::tick`] once per quantum of 128 samples for the same timing.

use crate::webaudio::{Biquad, Curve, Kind, Param, Phase, Rng, triangle};

const NOISE_LEN: usize = 2048;
const CLICKS: usize = 4;
/// The JS stops the drum voice 7 seconds after the last hit.
const IDLE_STOP: f64 = 7.0;

/// The wobble rate for a Beat speed. 0 is no wobble.
fn shake_rate(speed: f64) -> f64 {
    if speed < 0.04 { 0.0 } else { 0.9 * 9f64.powf(speed) }
}

/// The controls the drum reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// 0.25 to 1, from Base.
    pub tone: f64,
    /// 0, or 1/3 to 1, from Beat.
    pub speed: f64,
    pub held: bool,
}

#[derive(Debug, Clone)]
struct Body {
    phase: Phase,
    shake_phase: Phase,
    sweep: Param,
    tone: Param,
    shake: Param,
    depth: Param,
    gain: Param,
}

#[derive(Debug, Clone)]
struct Click {
    pos: f64,
    rate: f64,
    filter: Biquad,
    gain: Param,
    stop_at: f64,
}

#[derive(Debug, Clone)]
pub struct Drum {
    curve: Curve,
    noise: Vec<f64>,
    body: Option<Body>,
    clicks: [Option<Click>; CLICKS],
    settings: Settings,
    /// The hits of the roll so far.
    count: u32,
    next_roll: Option<f64>,
    idle_stop: f64,
    rng: Rng,
    sample_rate: f64,
}

impl Drum {
    pub fn new(sample_rate: f64, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let noise = (0..NOISE_LEN).map(|_| 2.0 * rng.float() - 1.0).collect();
        let k = 1.5f64;
        Drum {
            curve: Curve::from_index(2049, |b| {
                ((k * (b as f64 / 1024.0 - 1.0) + 0.16).tanh() - 0.16f64.tanh()) / k.tanh()
            }),
            noise,
            body: None,
            clicks: [const { None }; CLICKS],
            settings: Settings { tone: 0.5, speed: 0.4, held: false },
            count: 0,
            next_roll: None,
            idle_stop: 0.0,
            rng,
            sample_rate,
        }
    }

    fn hit(&mut self, strength: f64, now: f64) {
        let sr = self.sample_rate;
        let p = |v| Param::new(v, sr);
        let s = self.settings;
        let body = self.body.get_or_insert_with(|| Body {
            phase: Phase::default(),
            shake_phase: Phase::default(),
            sweep: p(0.0),
            tone: p(330.0 * 11f64.powf(s.tone)),
            shake: p(4.0),
            depth: p(0.0),
            gain: p(0.0),
        });
        let z = shake_rate(s.speed);
        body.sweep.cancel_from(now);
        body.sweep.set_target_at(strength, now, 0.0012);
        body.sweep.set_target_at(0.0, now + 0.008, if z > 0.0 { 1.054 } else { 0.62 });
        body.shake.set_target_at(if z > 0.0 { z } else { 1.0 }, now, 0.02);
        body.depth.set_target_at(if z > 0.0 { 0.34 } else { 0.0 }, now, 0.02);
        body.gain.cancel_from(now);
        body.gain.set_target_at(0.18 * (0.65 + 0.35 * strength), now, 0.0015);
        body.gain.set_target_at(0.0, now + 0.35, if z > 0.0 { 0.95 } else { 0.5 });

        let mut gain = p(0.38 * strength);
        gain.set_target_at(0.0, now + 0.001, 0.0035);
        let click = Click {
            pos: 0.0,
            rate: 0.8 + 0.5 * self.rng.float(),
            filter: Biquad::new(Kind::Lowpass, 5200.0, 2.0, sr),
            gain,
            stop_at: now + 0.035,
        };
        let slot = self.clicks.iter().position(Option::is_none).unwrap_or(0);
        self.clicks[slot] = Some(click);
        self.idle_stop = now + IDLE_STOP;
    }

    fn roll(&mut self, now: f64) {
        self.count += 1;
        let i = self.count as f64;
        let swell = (0.62 + 0.38 * (0.62 * i + 1.2).sin() * (0.23 * i).cos())
            * (0.85 + 0.3 * self.rng.float());
        self.hit(swell.max(0.16), now);
        let gap = if self.count.is_multiple_of(5) { 0.36 } else { 0.15 + 0.1 * self.rng.float() };
        self.next_roll = Some(now + gap);
    }

    pub fn update(&mut self, s: Settings, now: f64) {
        let press = s.held && !self.settings.held;
        let release = self.settings.held && !s.held;
        self.settings = s;
        if release {
            self.next_roll = None;
        }
        if press {
            self.count = 0;
            let strength = 0.92 + 0.12 * self.rng.float();
            self.hit(strength, now);
            self.next_roll = Some(now + 0.34);
        } else if let Some(b) = &mut self.body {
            let z = shake_rate(s.speed);
            b.tone.set_target_at(330.0 * 11f64.powf(s.tone), now, 0.02);
            b.shake.set_target_at(if z > 0.0 { z } else { 1.0 }, now, 0.02);
            b.depth.set_target_at(if z > 0.0 { 0.34 } else { 0.0 }, now, 0.02);
        }
    }

    /// The timers of the JS: the roll, and the stop after 7 idle seconds.
    pub fn tick(&mut self, now: f64) {
        if let Some(t) = self.next_roll
            && now >= t
        {
            self.roll(now);
        }
        if self.body.is_some() && now >= self.idle_stop {
            self.body = None;
        }
    }

    pub fn is_sounding(&self) -> bool {
        self.body.is_some() || self.clicks.iter().any(Option::is_some)
    }

    #[inline]
    pub fn process(&mut self, now: f64) -> f64 {
        let sr = self.sample_rate;
        let mut y = 0.0;
        if let Some(b) = &mut self.body {
            let shake = triangle(b.shake_phase.value) * b.depth.next(now);
            b.shake_phase.advance(b.shake.next(now), sr);
            let freq = 42.0 + b.sweep.next(now) * b.tone.next(now) * (1.0 + shake);
            let s = b.phase.sine();
            b.phase.advance(freq, sr);
            y += self.curve.apply(s) * b.gain.next(now);
        }
        for slot in &mut self.clicks {
            if let Some(c) = slot {
                let i = c.pos as usize;
                if now >= c.stop_at || i + 1 >= NOISE_LEN {
                    *slot = None;
                    continue;
                }
                let f = c.pos - i as f64;
                let n = self.noise[i] + (self.noise[i + 1] - self.noise[i]) * f;
                c.pos += c.rate;
                y += c.filter.process(n) * c.gain.next(now);
            }
        }
        y
    }

    pub fn reset(&mut self) {
        self.body = None;
        self.clicks = [const { None }; CLICKS];
        self.next_roll = None;
        self.settings.held = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_gives_one_hit_that_fades() {
        let sr = 48000.0;
        let mut d = Drum::new(sr, 1);
        d.update(Settings { tone: 0.5, speed: 0.0, held: true }, 0.0);
        d.update(Settings { tone: 0.5, speed: 0.0, held: false }, 0.05);
        let out: Vec<f64> = (0..(5.0 * sr) as usize)
            .map(|n| {
                let t = n as f64 / sr;
                if n % 128 == 0 {
                    d.tick(t);
                }
                d.process(t)
            })
            .collect();
        let peak = |a: f64, b: f64| {
            out[(a * sr) as usize..(b * sr) as usize].iter().fold(0.0f64, |m, v| m.max(v.abs()))
        };
        assert!(peak(0.0, 0.1) > 0.05, "the hit sounds");
        assert!(peak(4.5, 5.0) < 0.001, "the hit fades, and no roll follows");
    }
}
