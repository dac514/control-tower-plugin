//! `OscillatorNode` waves. Web Audio builds its waves without aliasing. The square wave here uses
//! PolyBLEP steps for that. The triangle and the sine run at low pitches or are pure, so they need
//! nothing.

/// The phase of an oscillator, from 0 up to 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct Phase {
    pub value: f64,
}

impl Phase {
    /// Move on by one sample at `freq`, and return the step taken.
    #[inline]
    pub fn advance(&mut self, freq: f64, sample_rate: f64) -> f64 {
        let step = freq / sample_rate;
        self.value = (self.value + step).rem_euclid(1.0);
        step
    }

    #[inline]
    pub fn sine(&self) -> f64 {
        (std::f64::consts::TAU * self.value).sin()
    }
}

/// A sine wave at a fixed pitch, for a slow LFO that runs on every sample. It turns a point
/// round a circle by one small step per sample, which costs a few products and no call to
/// `sin`. It starts at 0 and rises, as `Phase::sine` does.
#[derive(Debug, Clone, Copy)]
pub struct Lfo {
    sin: f64,
    cos: f64,
    /// The sine and the cosine of the step.
    step: (f64, f64),
}

impl Lfo {
    pub fn new(freq: f64, sample_rate: f64) -> Self {
        let angle = std::f64::consts::TAU * freq / sample_rate;
        Lfo { sin: 0.0, cos: 1.0, step: angle.sin_cos() }
    }

    #[inline]
    pub fn sine(&self) -> f64 {
        self.sin
    }

    /// Move on by one sample.
    #[inline]
    pub fn advance(&mut self) {
        let sin = self.sin * self.step.1 + self.cos * self.step.0;
        let cos = self.cos * self.step.1 - self.sin * self.step.0;
        // Rounding would let the point drift off the circle. This pulls it back.
        let keep = 1.5 - 0.5 * (sin * sin + cos * cos);
        self.sin = sin * keep;
        self.cos = cos * keep;
    }
}

/// The Web Audio triangle: 0 at phase 0, rising to 1 at a quarter.
#[inline]
pub fn triangle(phase: f64) -> f64 {
    if phase < 0.25 {
        4.0 * phase
    } else if phase < 0.75 {
        2.0 - 4.0 * phase
    } else {
        4.0 * phase - 4.0
    }
}

/// The correction for a step of 2 at phase 0, as PolyBLEP gives it.
#[inline]
fn blep(t: f64, dt: f64) -> f64 {
    if t < dt {
        let t = t / dt;
        2.0 * t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

/// Web Audio scales a wave so that its highest point is 1. A square built from its harmonics
/// overshoots each step by the Gibbs factor, 1.179, so its flat part sits at 1 / 1.179.
const SQUARE_LEVEL: f64 = 1.0 / 1.178_98;

/// The Web Audio square: positive for the first half of the phase, negative for the second half.
/// `dt` is the phase step per sample.
#[inline]
pub fn square(phase: f64, dt: f64) -> f64 {
    let dt = dt.abs().min(0.5);
    let naive = if phase < 0.5 { 1.0 } else { -1.0 };
    if dt <= 0.0 {
        return naive * SQUARE_LEVEL;
    }
    (naive + blep(phase, dt) - blep((phase + 0.5).rem_euclid(1.0), dt)) * SQUARE_LEVEL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lfo_follows_the_sine_of_a_phase_for_an_hour() {
        let sr = 48000.0;
        let mut lfo = Lfo::new(5.3, sr);
        let mut worst: f64 = 0.0;
        for n in 0..(3600.0 * sr) as usize {
            if n % 997 == 0 {
                let exact = (std::f64::consts::TAU * 5.3 * n as f64 / sr).sin();
                worst = worst.max((lfo.sine() - exact).abs());
            }
            lfo.advance();
        }
        assert!(worst < 1e-7, "the LFO drifted by {worst}");
    }
}
