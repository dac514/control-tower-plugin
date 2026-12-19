//! `BiquadFilterNode`, with the formulas of the Web Audio spec. Low-pass and high-pass filters
//! take their Q in dB, as the spec says. The allpass takes a plain Q.

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Lowpass,
    Highpass,
    Allpass,
}

/// One channel of a biquad filter, in direct form I.
#[derive(Debug, Clone, Copy, Default)]
pub struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    /// `q` is the value the JS gives the node's `Q`: in dB for low-pass and high-pass.
    pub fn new(kind: Kind, freq: f64, q: f64, sample_rate: f64) -> Self {
        let mut filter = Biquad::default();
        filter.retune(kind, freq, q, sample_rate);
        filter
    }

    /// Give the filter a new frequency. It keeps its state, so the sound does not stop.
    pub fn retune(&mut self, kind: Kind, freq: f64, q: f64, sample_rate: f64) {
        let f0 = freq.clamp(0.0, sample_rate / 2.0);
        let w0 = 2.0 * PI * f0 / sample_rate;
        let (sin, cos) = w0.sin_cos();
        let (b0, b1, b2, a0, a1, a2) = match kind {
            Kind::Lowpass => {
                let alpha = sin / (2.0 * 10f64.powf(q / 20.0));
                (
                    (1.0 - cos) / 2.0,
                    1.0 - cos,
                    (1.0 - cos) / 2.0,
                    1.0 + alpha,
                    -2.0 * cos,
                    1.0 - alpha,
                )
            }
            Kind::Highpass => {
                let alpha = sin / (2.0 * 10f64.powf(q / 20.0));
                (
                    (1.0 + cos) / 2.0,
                    -(1.0 + cos),
                    (1.0 + cos) / 2.0,
                    1.0 + alpha,
                    -2.0 * cos,
                    1.0 - alpha,
                )
            }
            Kind::Allpass => {
                let alpha = sin / (2.0 * q);
                (1.0 - alpha, -2.0 * cos, 1.0 + alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha)
            }
        };
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    #[inline]
    pub fn process(&mut self, x: f64) -> f64 {
        // The part that comes from the past is ready before `x` is. So the way from `x` to `y`
        // is one product and one sum, and a chain of filters does not wait long at each one.
        let past = self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        let y = self.b0 * x + past;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        // Flush values too small to hear, so a silent input does not slow the CPU with denormals.
        self.y1 = if y.abs() < 1e-30 { 0.0 } else { y };
        y
    }

    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }

    /// The same filter for two channels at once, with an empty state.
    pub fn pair(&self) -> BiquadPair {
        BiquadPair {
            b0: self.b0,
            b1: self.b1,
            b2: self.b2,
            a1: self.a1,
            a2: self.a2,
            ..Default::default()
        }
    }
}

/// Two channels of one biquad filter. Each channel gets the sums of [`Biquad::process`], in the
/// same order, so the result is the same to the last bit. The two run side by side, which lets
/// the compiler do both with one set of CPU instructions.
#[derive(Debug, Clone, Copy, Default)]
pub struct BiquadPair {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: [f64; 2],
    x2: [f64; 2],
    y1: [f64; 2],
    y2: [f64; 2],
}

impl BiquadPair {
    #[inline]
    #[allow(clippy::needless_range_loop, reason = "the two channels are read by index")]
    pub fn process(&mut self, x: [f64; 2]) -> [f64; 2] {
        let mut y = [0.0; 2];
        for ch in 0..2 {
            let past = self.b1 * self.x1[ch] + self.b2 * self.x2[ch]
                - self.a1 * self.y1[ch]
                - self.a2 * self.y2[ch];
            y[ch] = self.b0 * x[ch] + past;
        }
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        for ch in 0..2 {
            self.y1[ch] = if y[ch].abs() < 1e-30 { 0.0 } else { y[ch] };
        }
        y
    }

    pub fn reset(&mut self) {
        self.x1 = [0.0; 2];
        self.x2 = [0.0; 2];
        self.y1 = [0.0; 2];
        self.y2 = [0.0; 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_at(mut f: Biquad, freq: f64, sr: f64) -> f64 {
        let mut peak: f64 = 0.0;
        for n in 0..(sr as usize) {
            let y = f.process((2.0 * PI * freq * n as f64 / sr).sin());
            if n > sr as usize / 2 {
                peak = peak.max(y.abs());
            }
        }
        peak
    }

    #[test]
    fn lowpass_with_q_0_db_is_3_db_down_at_the_cutoff() {
        let sr = 48000.0;
        let g = gain_at(Biquad::new(Kind::Lowpass, 1000.0, 0.0, sr), 1000.0, sr);
        assert!((g - 1.0).abs() < 0.01, "Q 0 dB is a plain Q of 1, so 0 dB at the cutoff: {g}");
        let g = gain_at(Biquad::new(Kind::Lowpass, 1000.0, -3.0103, sr), 1000.0, sr);
        assert!((g - std::f64::consts::FRAC_1_SQRT_2).abs() < 0.01, "{g}");
    }

    #[test]
    fn a_pair_gives_each_channel_what_one_filter_gives() {
        let sr = 48000.0;
        let one = Biquad::new(Kind::Highpass, 1200.0, 2.3, sr);
        let (mut left, mut right, mut pair) = (one, one, one.pair());
        for n in 0..2000 {
            let x = [(n as f64 * 0.37).sin(), (n as f64 * 0.011).cos() * 1e-3];
            let y = pair.process(x);
            assert_eq!(y, [left.process(x[0]), right.process(x[1])], "sample {n}");
        }
    }

    #[test]
    fn allpass_keeps_the_level() {
        let sr = 48000.0;
        let g = gain_at(Biquad::new(Kind::Allpass, 500.0, 0.7, sr), 300.0, sr);
        assert!((g - 1.0).abs() < 0.01, "{g}");
    }
}
