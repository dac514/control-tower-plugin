//! Rust versions of the Web Audio nodes that Control Tower uses. Each one follows the Web Audio
//! spec, so the port sounds like the browser. Filters run in f64, as browsers do.

mod biquad;
mod delay;
mod iir;
mod osc;
mod param;
mod rng;
mod shaper;

pub use biquad::{Biquad, BiquadPair, Kind};
pub use delay::Delay;
pub use iir::Iir3;
pub use osc::{Lfo, Phase, square, triangle};
pub use param::Param;
pub use rng::Rng;
pub use shaper::Curve;

/// The Q in dB that the JS gives a low-pass or high-pass filter: `20 * log10(q)`.
pub fn q_db(q: f64) -> f64 {
    20.0 * q.log10()
}
