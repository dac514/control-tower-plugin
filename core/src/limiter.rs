//! The output stage. The JS ends with a `DynamicsCompressorNode` (threshold -3 dB, ratio 20, no
//! knee, attack 3 ms, release 250 ms) and a gain of 0.827. The spec gives no formula for that
//! node. Browsers add a makeup gain and a look-ahead of a few milliseconds.
//!
//! This port has no look-ahead, so it adds no latency. It keeps the makeup gain that Chrome
//! computes, `(1 / gain at full scale) ^ 0.6`, so quiet music passes at the level it has in the
//! browser.

const THRESHOLD_DB: f64 = -3.0;
const RATIO: f64 = 20.0;
const ATTACK: f64 = 0.003;
const RELEASE: f64 = 0.25;
const OUTPUT: f64 = 0.827;

/// The gain change in dB for a level in dB.
fn reduction_db(level_db: f64) -> f64 {
    if level_db <= THRESHOLD_DB {
        0.0
    } else {
        THRESHOLD_DB + (level_db - THRESHOLD_DB) / RATIO - level_db
    }
}

#[derive(Debug, Clone)]
pub struct Limiter {
    /// The gain change now, in dB.
    gain_db: f64,
    attack: f64,
    release: f64,
    makeup: f64,
    /// The threshold as a level, not in dB.
    threshold: f64,
}

impl Limiter {
    pub fn new(sample_rate: f64) -> Self {
        let full_scale = 10f64.powf(reduction_db(0.0) / 20.0);
        Limiter {
            gain_db: 0.0,
            attack: (-1.0 / (ATTACK * sample_rate)).exp(),
            release: (-1.0 / (RELEASE * sample_rate)).exp(),
            makeup: (1.0 / full_scale).powf(0.6) * OUTPUT,
            threshold: 10f64.powf(THRESHOLD_DB / 20.0),
        }
    }

    /// Process one frame of up to two channels in place.
    #[inline]
    pub fn process(&mut self, frame: &mut [f64; 2], channels: usize) {
        let peak = frame[..channels].iter().fold(0.0f64, |m, v| m.max(v.abs()));
        // Below the threshold there is nothing to hold down, and no logarithm to take.
        let want = if peak > self.threshold { reduction_db(20.0 * peak.log10()) } else { 0.0 };
        let k = if want < self.gain_db { self.attack } else { self.release };
        self.gain_db = want + (self.gain_db - want) * k;
        // A gain change too small to hear is none. Without this, the release would run on
        // towards zero for ever, and numbers that small are slow.
        if self.gain_db > -1e-9 {
            self.gain_db = 0.0;
        }
        let g = if self.gain_db == 0.0 {
            self.makeup
        } else {
            10f64.powf(self.gain_db / 20.0) * self.makeup
        };
        for v in &mut frame[..channels] {
            *v *= g;
        }
    }

    pub fn reset(&mut self) {
        self.gain_db = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_music_passes_at_about_its_level() {
        let mut l = Limiter::new(48000.0);
        let mut frame = [0.1, 0.1];
        l.process(&mut frame, 2);
        assert!((frame[0] - 0.1).abs() < 0.002, "{}", frame[0]);
    }

    #[test]
    fn loud_music_is_held_down() {
        let mut l = Limiter::new(48000.0);
        let mut out = 0.0;
        for _ in 0..48000 {
            let mut frame = [2.0, 2.0];
            l.process(&mut frame, 2);
            out = frame[0];
        }
        assert!(out < 0.9, "{out}");
    }
}
