//! `WaveShaperNode`: a curve lookup with linear steps between the points, as the spec says. An
//! input outside -1 to 1 takes the value at the end of the curve.

#[derive(Debug, Clone)]
pub struct Curve {
    points: Vec<f32>,
}

impl Curve {
    /// A curve of `len` points over -1 to 1, as the JS builds them with `Float32Array.from`.
    pub fn from_fn(len: usize, f: impl Fn(f64) -> f64) -> Self {
        let last = (len - 1) as f64;
        Curve { points: (0..len).map(|i| f(2.0 * i as f64 / last - 1.0) as f32).collect() }
    }

    /// A curve built from the index of each point, for the JS curves that use it directly.
    pub fn from_index(len: usize, f: impl Fn(usize) -> f64) -> Self {
        Curve { points: (0..len).map(|i| f(i) as f32).collect() }
    }

    #[inline]
    pub fn apply(&self, x: f64) -> f64 {
        let n = self.points.len();
        let v = (n - 1) as f64 / 2.0 * (x + 1.0);
        if v <= 0.0 {
            return self.points[0] as f64;
        }
        if v >= (n - 1) as f64 {
            return self.points[n - 1] as f64;
        }
        let k = v as usize;
        let f = v - k as f64;
        (1.0 - f) * self.points[k] as f64 + f * self.points[k + 1] as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_between_points_and_clamps_at_the_ends() {
        let c = Curve::from_fn(3, |x| x * 2.0);
        assert_eq!(c.apply(0.5), 1.0);
        assert_eq!(c.apply(5.0), 2.0);
        assert_eq!(c.apply(-5.0), -2.0);
    }
}
