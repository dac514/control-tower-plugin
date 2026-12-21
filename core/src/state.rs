//! Every control of Control Tower, with the values the JS uses (module 410577). Knob values run
//! from 0 to 1, as in the web app. The plugin turns its host parameters into these values.

/// The five ways of the preamp, from lowest to highest.
pub const WAYS: [&str; 5] = ["Sub", "Bass", "Mid", "High", "Tweet"];

/// The shapes of the siren.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sound {
    #[default]
    Wail,
    Pulse,
    TwoTone,
    Fall,
}

/// Beat 1, 2 and 3 are indexes 0 to 2. Index 3 is Off.
pub const BEAT_OFF: usize = 3;

/// The longest echo, in seconds. The web app stops at 420 ms. x2 and Sync go further: 1/2 with
/// x2 stays on the beat down to 60 BPM. A longer note is cut here, and the dial shows the cut.
pub const MAX_ECHO_SECONDS: f64 = 4.0;

/// The notes of Sync in beats, shortest first. T is a triplet and D is a dotted note.
pub const NOTE_BEATS: [f64; 11] =
    [0.125, 1.0 / 6.0, 0.25, 1.0 / 3.0, 0.375, 0.5, 2.0 / 3.0, 0.75, 1.0, 1.5, 2.0];
pub const NOTE_NAMES: [&str; 11] =
    ["1/32", "1/16 T", "1/16", "1/8 T", "1/16 D", "1/8", "1/4 T", "1/8 D", "1/4", "1/4 D", "1/2"];

/// The filters of the echo loop in the web app, in Hz.
pub const LO_CUT_HZ: f64 = 150.0;
pub const HI_CUT_HZ: f64 = 4800.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    /// The level of each way, 0 to 1. 0.5 is 0 dB.
    pub levels: [f64; 5],
    pub killed: [bool; 5],
    /// Echo feedback, 0 to 1.
    pub repeat: f64,
    /// Echo time, 0 to 1. See [`echo_seconds`].
    pub time: f64,
    pub sound: Sound,
    /// The siren pitch, 0 to 3.
    pub base: usize,
    /// The siren rate, 0 to 2, or [`BEAT_OFF`].
    pub beat: usize,
    pub siren_level: f64,
    pub siren_send: f64,
    pub growl: f64,
    /// The Sweep step, 0 (off) to 10.
    pub sweep: usize,
    pub echo_send: f64,
    pub echo_level: f64,
    /// Send: the music goes into the echo.
    pub echo_on: bool,
    pub erase_on: bool,
    pub siren_on: bool,
    pub drum_on: bool,
    /// A Crash hit fires when this turns on.
    pub crash: bool,

    // The tape deck row. The web app does not have it. The defaults leave its sound alone.
    /// The gain on the echo input, 0 to 1. 1 is +18 dB.
    pub drive: f64,
    /// The high-pass of the echo loop, in Hz.
    pub lo_cut: f64,
    /// The low-pass of the echo loop, in Hz.
    pub hi_cut: f64,
    /// x2: the echo time is doubled.
    pub double: bool,
    /// Sync: the echo time is `note` at `tempo`, not `time`.
    pub sync: bool,
    /// An index into [`NOTE_BEATS`].
    pub note: usize,
    /// The host tempo, in beats per minute.
    pub tempo: f64,
    /// Loop: the echo holds what it has.
    pub loop_on: bool,
    /// Reverse: the echo plays backwards.
    pub reverse_on: bool,
}

impl Default for State {
    /// The defaults of the web app.
    fn default() -> Self {
        State {
            levels: [0.5; 5],
            killed: [false; 5],
            repeat: 0.6,
            time: 0.77,
            sound: Sound::Wail,
            base: 1,
            beat: 1,
            siren_level: 0.65,
            siren_send: 0.6,
            growl: 0.0,
            sweep: 0,
            echo_send: 0.8,
            echo_level: 0.58,
            echo_on: false,
            erase_on: false,
            siren_on: false,
            drum_on: false,
            crash: false,
            drive: 0.0,
            lo_cut: LO_CUT_HZ,
            hi_cut: HI_CUT_HZ,
            double: false,
            sync: false,
            note: 7,
            tempo: 120.0,
            loop_on: false,
            reverse_on: false,
        }
    }
}

impl State {
    /// The echo time in seconds, after Sync and x2, up to [`MAX_ECHO_SECONDS`].
    pub fn echo_seconds(&self) -> f64 {
        let base = if self.sync {
            NOTE_BEATS[self.note.min(NOTE_BEATS.len() - 1)] * 60.0 / self.tempo.max(20.0)
        } else {
            echo_seconds(self.time)
        };
        let seconds = if self.double { 2.0 * base } else { base };
        seconds.min(MAX_ECHO_SECONDS)
    }

    /// The low-pass of the echo loop in Hz. x2 halves it, as a bucket-brigade chip loses treble
    /// when its clock slows down.
    pub fn echo_hi_cut(&self) -> f64 {
        if self.double { self.hi_cut / 2.0 } else { self.hi_cut }
    }
}

/// The gain of a way: -12 dB to +12 dB, or 0 when killed.
pub fn way_gain(level: f64, killed: bool) -> f64 {
    if killed { 0.0 } else { 10f64.powf((level - 0.5) * 24.0 / 20.0) }
}

/// The echo time in seconds: 40 ms to 420 ms.
pub fn echo_seconds(time: f64) -> f64 {
    0.04 + 0.38 * time
}

/// The echo time knob value for a time in seconds.
pub fn echo_time_from_seconds(seconds: f64) -> f64 {
    ((seconds - 0.04) / 0.38).clamp(0.0, 1.0)
}

/// The echo feedback for a Repeat value. Above 0.9 it goes past 1, and the echo feeds itself.
pub fn feedback(repeat: f64) -> f64 {
    if repeat <= 0.9 { 0.2 + 0.8 * repeat / 0.9 } else { 1.0 + 4.0 * (repeat - 0.9) }
}

/// The cutoff of each Sweep step, in Hz. Step 0 is off.
pub const SWEEP_STEPS: [f64; 11] =
    [0.0, 70.0, 100.0, 150.0, 250.0, 500.0, 1000.0, 2000.0, 3000.0, 5000.0, 7500.0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_echo_time_is_that_of_the_web_app() {
        let s = State::default();
        assert_eq!(s.echo_seconds(), echo_seconds(s.time));
        assert_eq!(s.echo_hi_cut(), HI_CUT_HZ);
    }

    #[test]
    fn x2_doubles_the_time_and_halves_the_hi_cut() {
        let s = State { double: true, ..State::default() };
        assert_eq!(s.echo_seconds(), 2.0 * echo_seconds(s.time));
        assert_eq!(s.echo_hi_cut(), 2400.0);
    }

    #[test]
    fn sync_takes_the_time_from_the_tempo() {
        let s = State { sync: true, ..State::default() };
        assert_eq!(NOTE_NAMES[s.note], "1/8 D");
        assert!((s.echo_seconds() - 0.375).abs() < 1e-12, "1/8 D at 120 BPM is 375 ms");
        let s = State { tempo: 140.0, note: 8, double: true, ..s };
        assert!((s.echo_seconds() - 2.0 * 60.0 / 140.0).abs() < 1e-12, "x2 doubles a note too");
    }

    #[test]
    fn a_long_note_at_a_slow_tempo_is_capped() {
        let s = State { sync: true, note: 10, tempo: 50.0, ..State::default() };
        assert!((s.echo_seconds() - 2.4).abs() < 1e-12, "1/2 at 50 BPM fits");
        let s = State { double: true, ..s };
        assert_eq!(s.echo_seconds(), MAX_ECHO_SECONDS, "1/2 with x2 at 50 BPM is 4.8 s");
    }
}
