//! Crash (module 78911): one hit of spring reverb, from one of four samples. Each hit picks a
//! sample at random, but not the one played last. It plays at a rate from 0.94 to 1.04, at half
//! gain, from the point where the sample first goes above 0.01.

use crate::webaudio::Rng;

const VOICES: usize = 8;

/// A decoded sample, mono.
#[derive(Debug, Clone)]
pub struct Sample {
    pub data: Vec<f32>,
    pub sample_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct Voice {
    sample: usize,
    pos: f64,
    step: f64,
}

#[derive(Debug, Clone)]
pub struct Crash {
    samples: Vec<Sample>,
    /// Where each sample first goes above 0.01.
    starts: Vec<f64>,
    voices: [Option<Voice>; VOICES],
    last: Option<usize>,
    rng: Rng,
    sample_rate: f64,
}

impl Crash {
    pub fn new(samples: Vec<Sample>, sample_rate: f64, seed: u64) -> Self {
        let starts = samples
            .iter()
            .map(|s| s.data.iter().position(|v| v.abs() > 0.01).unwrap_or(0) as f64)
            .collect();
        Crash {
            samples,
            starts,
            voices: [None; VOICES],
            last: None,
            rng: Rng::new(seed),
            sample_rate,
        }
    }

    pub fn strike(&mut self) {
        let n = self.samples.len();
        if n == 0 {
            return;
        }
        let choices = (0..n).filter(|&i| Some(i) != self.last).count();
        let pick = if choices == 0 {
            self.last.unwrap_or(0)
        } else {
            let k = ((self.rng.float() * choices as f64) as usize).min(choices - 1);
            (0..n).filter(|&i| Some(i) != self.last).nth(k).unwrap_or(0)
        };
        self.last = Some(pick);
        let rate = 0.94 + 0.1 * self.rng.float();
        let voice = Voice {
            sample: pick,
            pos: self.starts[pick],
            step: rate * self.samples[pick].sample_rate / self.sample_rate,
        };
        let slot = self.voices.iter().position(Option::is_none).unwrap_or(0);
        self.voices[slot] = Some(voice);
    }

    pub fn is_sounding(&self) -> bool {
        self.voices.iter().any(Option::is_some)
    }

    #[inline]
    pub fn process(&mut self) -> f64 {
        let mut y = 0.0;
        for slot in &mut self.voices {
            if let Some(v) = slot {
                let data = &self.samples[v.sample].data;
                let i = v.pos as usize;
                if i + 1 >= data.len() {
                    *slot = None;
                    continue;
                }
                let f = v.pos - i as f64;
                y += 0.5 * (data[i] as f64 + (data[i + 1] as f64 - data[i] as f64) * f);
                v.pos += v.step;
            }
        }
        y
    }

    pub fn reset(&mut self) {
        self.voices = [None; VOICES];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_the_same_sample_twice_in_a_row() {
        let samples =
            (0..4).map(|_| Sample { data: vec![0.5; 100], sample_rate: 48000.0 }).collect();
        let mut c = Crash::new(samples, 48000.0, 7);
        let mut last = None;
        for _ in 0..50 {
            c.strike();
            assert_ne!(c.last, last);
            last = c.last;
        }
    }
}
