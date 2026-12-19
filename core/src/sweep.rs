//! Sweep (module 114156): a third-order high-pass filter in 11 steps, from off to 7.5 kHz. A step
//! change crossfades for 4 ms from the old filter to the new one. The filters live in slots made
//! in advance, so a change never allocates.

use crate::state::SWEEP_STEPS;
use crate::webaudio::{Iir3, Param};
use std::f64::consts::PI;

const SLOTS: usize = 4;
/// The JS drops the old filter 120 ms after a change.
const DROP_AFTER: f64 = 0.12;

/// The coefficients the JS computes for a cutoff.
fn coefficients(freq: f64, sample_rate: f64) -> ([f64; 4], [f64; 4]) {
    let c = 1.0 / (PI * freq / sample_rate).tan();
    let (d, e, f, g) = (0.925 * c.powi(3), 1.4 * c.powi(2), 1.85 * c, 1.0);
    let h = [d + e + f + g, -3.0 * d - e + f + 3.0 * g, 3.0 * d - e - f + 3.0 * g, -d + e - f + g];
    ([d, -3.0 * d, 3.0 * d, -d], h)
}

#[derive(Debug, Clone)]
struct Slot {
    /// None: step 0, a plain pass.
    filters: [Option<Iir3>; 2],
    gain: Param,
    /// The slot plays until this time. Infinity for the current slot.
    until: f64,
}

#[derive(Debug, Clone)]
pub struct Sweep {
    slots: [Slot; SLOTS],
    current: Option<usize>,
    step: Option<usize>,
    sample_rate: f64,
}

impl Sweep {
    pub fn new(sample_rate: f64) -> Self {
        let slot = Slot { filters: [None; 2], gain: Param::new(0.0, sample_rate), until: 0.0 };
        Sweep {
            slots: std::array::from_fn(|_| slot.clone()),
            current: None,
            step: None,
            sample_rate,
        }
    }

    pub fn update(&mut self, step: usize, now: f64) {
        let step = step.min(SWEEP_STEPS.len() - 1);
        if self.step == Some(step) {
            return;
        }
        let freq = SWEEP_STEPS[step];
        let filter = (freq > 0.0).then(|| {
            let (ff, fb) = coefficients(freq, self.sample_rate);
            Iir3::new(ff, fb)
        });
        // A free slot, or else the one that ends first.
        let free = (0..SLOTS)
            .filter(|&i| Some(i) != self.current)
            .min_by(|&a, &b| self.slots[a].until.total_cmp(&self.slots[b].until))
            .unwrap_or(0);
        let new = &mut self.slots[free];
        new.filters = [filter; 2];
        new.until = f64::INFINITY;
        match self.current {
            Some(old) => {
                new.gain.reset(0.0);
                new.gain.set_target_at(1.0, now, 0.004);
                let old = &mut self.slots[old];
                old.gain.cancel_from(now);
                old.gain.set_target_at(0.0, now, 0.004);
                old.until = now + DROP_AFTER;
            }
            None => new.gain.reset(1.0),
        }
        self.current = Some(free);
        self.step = Some(step);
    }

    /// Filter one frame of up to two channels in place.
    #[inline]
    pub fn process(&mut self, frame: &mut [f64; 2], channels: usize, now: f64) {
        let input = *frame;
        *frame = [0.0; 2];
        for slot in &mut self.slots {
            if now >= slot.until {
                continue;
            }
            let g = slot.gain.next(now);
            for ch in 0..channels {
                let y = match &mut slot.filters[ch] {
                    Some(f) => f.process(input[ch]),
                    None => input[ch],
                };
                frame[ch] += y * g;
            }
        }
    }

    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            for f in slot.filters.iter_mut().flatten() {
                f.reset();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(step: usize, freq: f64) -> f64 {
        let sr = 48000.0;
        let mut s = Sweep::new(sr);
        s.update(step, 0.0);
        let mut peak: f64 = 0.0;
        for n in 0..(sr as usize) {
            let t = n as f64 / sr;
            let mut frame = [(2.0 * PI * freq * t).sin(), 0.0];
            s.process(&mut frame, 1, t);
            if n > sr as usize / 2 {
                peak = peak.max(frame[0].abs());
            }
        }
        peak
    }

    #[test]
    fn each_step_cuts_below_its_frequency() {
        assert!((level(0, 50.0) - 1.0).abs() < 1e-9, "step 0 is off");
        for (step, &f) in SWEEP_STEPS.iter().enumerate().skip(1) {
            assert!(level(step, f / 4.0) < 0.1, "step {step} keeps {} Hz", f / 4.0);
            assert!(level(step, (f * 4.0).min(20000.0)) > 0.9, "step {step} cuts above");
        }
    }
}
