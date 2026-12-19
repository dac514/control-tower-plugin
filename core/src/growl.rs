//! Growl (module 827024): grit for the Sub and Bass bands. An envelope follower scales the band
//! to a steady level. A curve then adds harmonics only, and the envelope scales the result back.
//! Filters shape the grit, and it is added to the band before the band level.
//!
//! The detector is mono, as in the JS.

use crate::webaudio::{Biquad, Curve, Kind, Param, q_db};
use std::f64::consts::PI;

const CURVE_LEN: usize = 8193;
/// The JS disconnects the input 300 ms after Growl goes to 0.
const OFF_DELAY: f64 = 0.3;

/// The settings of one band.
#[derive(Debug, Clone, Copy)]
pub struct Band {
    pub top: f64,
    pub strength: f64,
}

pub const SUB: Band = Band { top: 520.0, strength: 1.0 };
pub const BASS: Band = Band { top: 850.0, strength: 2.4 };

fn base_curve(a: f64) -> f64 {
    (4.2 * (a + 0.07)).tanh() - 0.16 * (9.0 * a).tanh() * (-((a / 0.3).powi(2))).exp()
}

/// The three curves, which every Growl shares.
#[derive(Debug, Clone)]
pub struct Curves {
    grit: Curve,
    abs: Curve,
    inverse: Curve,
}

impl Curves {
    pub fn new() -> Self {
        // Take the fundamental and the DC out of the base curve, so it adds harmonics only.
        let (mut b, mut c) = (0.0, 0.0);
        for d in 0..2048 {
            let e = 2.0 * PI * (d as f64 + 0.5) / 2048.0;
            b += 2.0 * base_curve(e.sin()) * e.sin() / 2048.0;
            c += base_curve(e.sin()) / 2048.0;
        }
        let k = move |d: f64| base_curve(d) - b * d - c;
        Curves {
            grit: Curve::from_fn(CURVE_LEN, |a| k(2.0 * a)),
            abs: Curve::from_fn(CURVE_LEN, f64::abs),
            inverse: Curve::from_fn(CURVE_LEN, |a| {
                let b = 0.5 * a.max(0.0);
                if b < 0.0015 { b / 225e-8 } else { 1.0 / b }
            }),
        }
    }
}

impl Default for Curves {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct Growl {
    envelope: Biquad,
    high: Biquad,
    low: Biquad,
    low2: Biquad,
    strength: f64,
    amount: Param,
    /// The input is connected.
    active: bool,
    /// When the input is disconnected, after Growl went to 0.
    off_at: Option<f64>,
}

impl Growl {
    pub fn new(band: Band, sample_rate: f64) -> Self {
        let filter = |kind, f, q: f64| Biquad::new(kind, f, q_db(q), sample_rate);
        Growl {
            envelope: filter(Kind::Lowpass, 9.0, 0.6),
            high: filter(Kind::Highpass, 70.0, 0.7),
            low: filter(Kind::Lowpass, band.top, 0.75),
            low2: filter(Kind::Lowpass, 1.5 * band.top, 0.6),
            strength: band.strength,
            amount: Param::new(0.0, sample_rate),
            active: false,
            off_at: None,
        }
    }

    /// Set the Growl knob, 0 to 1.
    pub fn update(&mut self, growl: f64, now: f64) {
        if growl == 0.0 && !self.active {
            return;
        }
        self.off_at = None;
        if growl > 0.0 && !self.active {
            self.reset_filters();
            self.active = true;
        }
        self.amount.cancel_from(now);
        self.amount.set_target_at(1.75 * growl.powf(1.3), now, 0.02);
        if growl == 0.0 {
            self.off_at = Some(now + OFF_DELAY);
        }
    }

    /// The grit for one mono sample of the band.
    #[inline]
    pub fn process(&mut self, c: &Curves, x: f64, now: f64) -> f64 {
        if let Some(t) = self.off_at
            && now >= t
        {
            self.off_at = None;
            self.active = false;
        }
        if !self.active {
            return 0.0;
        }
        let env = self.envelope.process(c.abs.apply(x));
        let normal = x * c.inverse.apply(2.0 * env);
        let grit = c.grit.apply(normal / PI) * env * PI / 2.0;
        let y = self.low2.process(self.low.process(self.high.process(grit)));
        y * self.strength * self.amount.next(now)
    }

    fn reset_filters(&mut self) {
        for f in [&mut self.envelope, &mut self.high, &mut self.low, &mut self.low2] {
            f.reset();
        }
    }

    pub fn reset(&mut self) {
        self.reset_filters();
        self.amount.reset(0.0);
        self.active = false;
        self.off_at = None;
    }
}
