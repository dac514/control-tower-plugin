//! `IIRFilterNode` of the third order, as Sweep builds it.

/// One channel of a third-order IIR filter. The coefficients are normalised, so `a[0]` is 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct Iir3 {
    b: [f64; 4],
    a: [f64; 4],
    x: [f64; 3],
    y: [f64; 3],
}

impl Iir3 {
    pub fn new(feedforward: [f64; 4], feedback: [f64; 4]) -> Self {
        let a0 = feedback[0];
        Iir3 {
            b: feedforward.map(|v| v / a0),
            a: feedback.map(|v| v / a0),
            x: [0.0; 3],
            y: [0.0; 3],
        }
    }

    #[inline]
    pub fn process(&mut self, x: f64) -> f64 {
        let y =
            self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1] + self.b[3] * self.x[2]
                - self.a[1] * self.y[0]
                - self.a[2] * self.y[1]
                - self.a[3] * self.y[2];
        self.x = [x, self.x[0], self.x[1]];
        let y = if y.abs() < 1e-30 { 0.0 } else { y };
        self.y = [y, self.y[0], self.y[1]];
        y
    }

    pub fn reset(&mut self) {
        self.x = [0.0; 3];
        self.y = [0.0; 3];
    }
}
