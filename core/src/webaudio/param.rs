//! `AudioParam`: a value that moves over time. It supports the three calls the JS uses:
//! `setValueAtTime`, `setTargetAtTime` and `cancelScheduledValues`. Times are in seconds, on the
//! engine's clock. The queue has a fixed size, so scheduling never allocates.

const CAPACITY: usize = 8;

#[derive(Debug, Clone, Copy)]
enum Kind {
    Set(f64),
    /// The target and the time constant in seconds.
    Target(f64, f64),
}

#[derive(Debug, Clone, Copy)]
struct Event {
    time: f64,
    kind: Kind,
}

#[derive(Debug, Clone)]
pub struct Param {
    value: f64,
    /// The running `setTargetAtTime`: its target and its factor per sample.
    target: Option<(f64, f64)>,
    events: [Event; CAPACITY],
    len: usize,
    sample_rate: f64,
}

impl Param {
    pub fn new(value: f64, sample_rate: f64) -> Self {
        Param {
            value,
            target: None,
            events: [Event { time: 0.0, kind: Kind::Set(0.0) }; CAPACITY],
            len: 0,
            sample_rate,
        }
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    /// The value is steady: no event waits and no target is still moving.
    pub fn is_steady(&self) -> bool {
        self.len == 0 && self.target.is_none()
    }

    fn insert(&mut self, event: Event) {
        if self.len == CAPACITY {
            // Never expected. Drop the oldest event rather than allocate.
            self.events.copy_within(1.., 0);
            self.len -= 1;
        }
        // After every event at the same time, so that events at one time apply in order.
        let at =
            self.events[..self.len].iter().position(|e| e.time > event.time).unwrap_or(self.len);
        self.events.copy_within(at..self.len, at + 1);
        self.events[at] = event;
        self.len += 1;
    }

    pub fn set_value_at(&mut self, value: f64, time: f64) {
        self.insert(Event { time, kind: Kind::Set(value) });
    }

    pub fn set_target_at(&mut self, target: f64, time: f64, tau: f64) {
        self.insert(Event { time, kind: Kind::Target(target, tau) });
    }

    /// Remove every event at `time` or later. A target that started earlier keeps going.
    pub fn cancel_from(&mut self, time: f64) {
        self.len = self.events[..self.len].iter().position(|e| e.time >= time).unwrap_or(self.len);
    }

    /// The value at `now`, then one sample on.
    #[inline]
    pub fn next(&mut self, now: f64) -> f64 {
        while self.len > 0 && self.events[0].time <= now {
            let e = self.events[0];
            self.events.copy_within(1..self.len, 0);
            self.len -= 1;
            match e.kind {
                Kind::Set(v) => {
                    self.value = v;
                    self.target = None;
                }
                Kind::Target(v, tau) => {
                    let factor =
                        if tau > 0.0 { (-1.0 / (tau * self.sample_rate)).exp() } else { 0.0 };
                    self.target = Some((v, factor));
                }
            }
        }
        let out = self.value;
        if let Some((target, factor)) = self.target {
            let next = target + (self.value - target) * factor;
            if (next - target).abs() < 1e-9 {
                self.value = target;
                self.target = None;
            } else {
                self.value = next;
            }
        }
        out
    }

    /// Jump to `value` at once and forget every event.
    pub fn reset(&mut self, value: f64) {
        self.value = value;
        self.target = None;
        self.len = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_moves_by_its_time_constant() {
        let sr = 1000.0;
        let mut p = Param::new(0.0, sr);
        p.set_target_at(1.0, 0.0, 0.1);
        let mut v = 0.0;
        for n in 0..=100 {
            v = p.next(n as f64 / sr);
        }
        // One time constant: 63% of the way.
        assert!((v - (1.0 - (-1.0f64).exp())).abs() < 0.01, "{v}");
    }

    #[test]
    fn events_apply_at_their_time_and_cancel_removes_later_ones() {
        let sr = 1000.0;
        let mut p = Param::new(0.0, sr);
        p.set_value_at(1.0, 0.005);
        p.set_value_at(2.0, 0.010);
        p.cancel_from(0.008);
        let vals: Vec<f64> = (0..20).map(|n| p.next(n as f64 / sr)).collect();
        assert_eq!(vals[4], 0.0);
        assert_eq!(vals[5], 1.0);
        assert_eq!(vals[15], 1.0);
    }
}
