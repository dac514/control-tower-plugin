//! `DelayNode`: one channel, with a fractional delay time read by linear steps. The echo also
//! reads it at a fixed place, for its tape loop.

#[derive(Debug, Clone)]
pub struct Delay {
    buf: Vec<f64>,
    write: usize,
}

impl Delay {
    /// A delay line that holds up to `max_samples`.
    pub fn new(max_samples: usize) -> Self {
        Delay { buf: vec![0.0; max_samples + 2], write: 0 }
    }

    /// The sample `delay` samples before the next write.
    #[inline]
    pub fn read(&self, delay: f64) -> f64 {
        let n = self.buf.len();
        let d = delay.clamp(1.0, (n - 2) as f64);
        let pos = self.write as f64 + n as f64 - d;
        let i = pos as usize;
        let f = pos - i as f64;
        let a = self.buf[i % n];
        let b = self.buf[(i + 1) % n];
        a + (b - a) * f
    }

    #[inline]
    pub fn write(&mut self, x: f64) {
        self.buf[self.write] = x;
        self.write = (self.write + 1) % self.buf.len();
    }

    /// How many samples the line holds.
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Where the next write goes. Positions count up from older to newer samples.
    pub fn head(&self) -> usize {
        self.write
    }

    /// The sample at a position of the line, which wraps round. A tape loop reads the line this
    /// way while nothing writes to it.
    #[inline]
    pub fn at(&self, pos: f64) -> f64 {
        let n = self.buf.len();
        let p = pos.rem_euclid(n as f64);
        let i = (p as usize).min(n - 1);
        let f = p - i as f64;
        let a = self.buf[i];
        let b = self.buf[(i + 1) % n];
        a + (b - a) * f
    }

    /// Multiply the sample at a whole position by `gain`: the erase head of a tape loop.
    #[inline]
    pub fn scale(&mut self, pos: i64, gain: f64) {
        let n = self.buf.len() as i64;
        self.buf[pos.rem_euclid(n) as usize] *= gain;
    }

    pub fn reset(&mut self) {
        self.buf.fill(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_after_the_delay() {
        let mut d = Delay::new(100);
        for n in 0..50 {
            let y = d.read(10.0);
            assert_eq!(y, if n == 10 { 1.0 } else { 0.0 });
            d.write(if n == 0 { 1.0 } else { 0.0 });
        }
    }
}
