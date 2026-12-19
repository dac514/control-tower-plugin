//! The five-band crossover of the preamp (module 940024). It splits at 90, 200, 1200 and
//! 6000 Hz. Each split is four Butterworth biquads, so 48 dB per octave. Each band then gets
//! allpass filters at the higher splits, so the five bands add back to a flat sum.
//!
//! The JS also has a bypass path of allpass filters for a flat preamp. It sounds the same as the
//! crossover, so the port leaves it out.
//!
//! The crossover is most of the work of the engine: 44 filters for each channel and each sample.
//! [`StereoCrossover`] runs the two channels side by side, which takes about half the time.

use crate::webaudio::{Biquad, BiquadPair, Kind, q_db};

pub const SPLITS: [f64; 4] = [90.0, 200.0, 1200.0, 6000.0];
const Q: [f64; 2] = [0.5412, 1.3066];

/// One channel of the crossover.
#[derive(Debug, Clone)]
pub struct Crossover {
    low: [[Biquad; 4]; 4],
    high: [[Biquad; 4]; 4],
    /// The allpass filters of each band, and how many it uses.
    allpass: [[Biquad; 6]; 5],
    allpass_len: [usize; 5],
}

impl Crossover {
    pub fn new(sample_rate: f64) -> Self {
        let chain =
            |kind, f| [Q[0], Q[1], Q[0], Q[1]].map(|q| Biquad::new(kind, f, q_db(q), sample_rate));
        let low = SPLITS.map(|f| chain(Kind::Lowpass, f));
        let high = SPLITS.map(|f| chain(Kind::Highpass, f));
        let mut allpass = [[Biquad::default(); 6]; 5];
        let mut allpass_len = [0; 5];
        for band in 0..5 {
            let mut n = 0;
            for &f in SPLITS.iter().skip(band + 1) {
                for q in Q {
                    allpass[band][n] = Biquad::new(Kind::Allpass, f, q, sample_rate);
                    n += 1;
                }
            }
            allpass_len[band] = n;
        }
        Crossover { low, high, allpass, allpass_len }
    }

    /// Split one sample into the five bands.
    #[inline]
    pub fn process(&mut self, x: f64) -> [f64; 5] {
        let mut out = [0.0; 5];
        let mut rest = x;
        let splits =
            self.low.iter_mut().zip(&mut self.high).zip(&mut self.allpass).zip(self.allpass_len);
        for (band, (((low, high), allpass), n)) in out.iter_mut().zip(splits) {
            let mut lo = rest;
            for f in low {
                lo = f.process(lo);
            }
            let mut hi = rest;
            for f in high {
                hi = f.process(hi);
            }
            for f in &mut allpass[..n] {
                lo = f.process(lo);
            }
            *band = lo;
            rest = hi;
        }
        out[4] = rest;
        out
    }

    pub fn reset(&mut self) {
        self.low.iter_mut().flatten().for_each(Biquad::reset);
        self.high.iter_mut().flatten().for_each(Biquad::reset);
        self.allpass.iter_mut().flatten().for_each(Biquad::reset);
    }
}

/// Both channels of the crossover, with the filters of [`Crossover`]. Each channel gets the
/// bands that a `Crossover` of its own gives, to the last bit.
#[derive(Debug, Clone)]
pub struct StereoCrossover {
    low: [[BiquadPair; 4]; 4],
    high: [[BiquadPair; 4]; 4],
    allpass: [[BiquadPair; 6]; 5],
    allpass_len: [usize; 5],
}

impl StereoCrossover {
    pub fn new(sample_rate: f64) -> Self {
        let one = Crossover::new(sample_rate);
        StereoCrossover {
            low: one.low.map(|chain| chain.map(|f| f.pair())),
            high: one.high.map(|chain| chain.map(|f| f.pair())),
            allpass: one.allpass.map(|chain| chain.map(|f| f.pair())),
            allpass_len: one.allpass_len,
        }
    }

    /// Split one sample of each channel into its five bands: `out[band][channel]`.
    #[inline]
    pub fn process(&mut self, x: [f64; 2]) -> [[f64; 2]; 5] {
        let mut out = [[0.0; 2]; 5];
        let mut rest = x;
        let splits =
            self.low.iter_mut().zip(&mut self.high).zip(&mut self.allpass).zip(self.allpass_len);
        for (band, (((low, high), allpass), n)) in out.iter_mut().zip(splits) {
            let mut lo = rest;
            for f in low {
                lo = f.process(lo);
            }
            let mut hi = rest;
            for f in high {
                hi = f.process(hi);
            }
            for f in &mut allpass[..n] {
                lo = f.process(lo);
            }
            *band = lo;
            rest = hi;
        }
        out[4] = rest;
        out
    }

    pub fn reset(&mut self) {
        self.low.iter_mut().flatten().for_each(BiquadPair::reset);
        self.high.iter_mut().flatten().for_each(BiquadPair::reset);
        self.allpass.iter_mut().flatten().for_each(BiquadPair::reset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stereo_crossover_gives_each_channel_the_bands_of_its_own_crossover() {
        let sr = 48000.0;
        let (mut left, mut right) = (Crossover::new(sr), Crossover::new(sr));
        let mut both = StereoCrossover::new(sr);
        for n in 0..4000 {
            let t = n as f64 / sr;
            let x = [(600.0 * t).sin() + 0.3 * (40000.0 * t).sin(), 0.5 * (9000.0 * t).cos()];
            let (l, r) = (left.process(x[0]), right.process(x[1]));
            let bands = both.process(x);
            for b in 0..5 {
                assert_eq!(bands[b], [l[b], r[b]], "sample {n}, band {b}");
            }
        }
    }
    use std::f64::consts::PI;

    /// The RMS level of each band and of their sum for a sine of RMS 1, after it settles. RMS,
    /// because a sampled peak misses the true peak at some frequencies.
    fn levels(freq: f64) -> ([f64; 5], f64) {
        let sr = 48000.0;
        let mut x = Crossover::new(sr);
        let mut bands = [0.0f64; 5];
        let mut sum = 0.0f64;
        let skip = sr as usize / 2;
        for n in 0..(sr as usize) {
            let b = x.process(2f64.sqrt() * (2.0 * PI * freq * n as f64 / sr).sin());
            if n >= skip {
                for i in 0..5 {
                    bands[i] += b[i] * b[i];
                }
                sum += b.iter().sum::<f64>().powi(2);
            }
        }
        let n = (sr as usize - skip) as f64;
        (bands.map(|v| (v / n).sqrt()), (sum / n).sqrt())
    }

    #[test]
    fn the_bands_add_back_to_a_flat_sum() {
        for f in [40.0, 90.0, 150.0, 500.0, 1200.0, 3000.0, 6000.0, 12000.0] {
            let (_, sum) = levels(f);
            let db = 20.0 * sum.log10();
            assert!(db.abs() < 0.1, "{f} Hz sums to {db} dB");
        }
    }

    #[test]
    fn each_band_holds_its_own_range() {
        // A centre for each band, and the band that must carry it.
        for (f, band) in [(40.0, 0), (135.0, 1), (500.0, 2), (2700.0, 3), (12000.0, 4)] {
            let (b, _) = levels(f);
            for (i, level) in b.iter().enumerate() {
                if i == band {
                    assert!(*level > 0.9, "{f} Hz: band {i} is {level}");
                } else if (i as i32 - band as i32).abs() > 1 {
                    assert!(*level < 0.001, "{f} Hz leaks {level} into band {i}");
                }
            }
        }
    }
}
