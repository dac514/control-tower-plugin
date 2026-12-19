//! The host parameters: every control of Control Tower, so a host can map, automate and record
//! it. The defaults are those of the web app.
//!
//! Saved projects depend on every `#[id]` here, on every enum variant `#[id]`, and on the order of
//! the variants. Never change them.
//!
//! Some hosts store automation by the place of a parameter in this list. So a new parameter goes
//! at the end of [`TowerParams`], never in the middle.

use control_tower_core::state::{BEAT_OFF, SWEEP_STEPS, State, echo_time_from_seconds};
use control_tower_core::{Sound, state};
use nice_plug::prelude::*;
use std::sync::Arc;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SirenMode {
    #[id = "wail"]
    Wail,
    #[id = "pulse"]
    Pulse,
    #[id = "two_tone"]
    #[name = "Two Tone"]
    TwoTone,
    #[id = "fall"]
    Fall,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beat {
    #[id = "1"]
    #[name = "1"]
    One,
    #[id = "2"]
    #[name = "2"]
    Two,
    #[id = "3"]
    #[name = "3"]
    Three,
    #[id = "off"]
    Off,
}

/// The notes of Sync, shortest first, in the order of `NOTE_BEATS` in the core. T is a triplet
/// and D is a dotted note.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EchoNote {
    #[id = "1_32"]
    #[name = "1/32"]
    N32,
    #[id = "1_16t"]
    #[name = "1/16 T"]
    N16T,
    #[id = "1_16"]
    #[name = "1/16"]
    N16,
    #[id = "1_8t"]
    #[name = "1/8 T"]
    N8T,
    #[id = "1_16d"]
    #[name = "1/16 D"]
    N16D,
    #[id = "1_8"]
    #[name = "1/8"]
    N8,
    #[id = "1_4t"]
    #[name = "1/4 T"]
    N4T,
    #[id = "1_8d"]
    #[name = "1/8 D"]
    N8D,
    #[id = "1_4"]
    #[name = "1/4"]
    N4,
    #[id = "1_4d"]
    #[name = "1/4 D"]
    N4D,
    #[id = "1_2"]
    #[name = "1/2"]
    N2,
}

#[derive(Params)]
pub struct TowerParams {
    #[id = "sub"]
    pub sub: FloatParam,
    #[id = "bass"]
    pub bass: FloatParam,
    #[id = "mid"]
    pub mid: FloatParam,
    #[id = "high"]
    pub high: FloatParam,
    #[id = "tweet"]
    pub tweet: FloatParam,
    #[id = "kill_sub"]
    pub kill_sub: BoolParam,
    #[id = "kill_bass"]
    pub kill_bass: BoolParam,
    #[id = "kill_mid"]
    pub kill_mid: BoolParam,
    #[id = "kill_high"]
    pub kill_high: BoolParam,
    #[id = "kill_tweet"]
    pub kill_tweet: BoolParam,
    #[id = "growl"]
    pub growl: FloatParam,
    /// 0 is off, 1 to 10 are 70 Hz to 7.5 kHz.
    #[id = "sweep"]
    pub sweep: IntParam,
    /// How much of the music goes into the echo while Send is on.
    #[id = "echo_send"]
    pub echo_send: FloatParam,
    #[id = "send"]
    pub send: BoolParam,
    #[id = "repeat"]
    pub repeat: FloatParam,
    /// In milliseconds.
    #[id = "echo_time"]
    pub echo_time: FloatParam,
    #[id = "erase"]
    pub erase: BoolParam,
    #[id = "echo_level"]
    pub echo_level: FloatParam,
    /// A hit fires when it turns on.
    #[id = "crash"]
    pub crash: BoolParam,
    /// 1 to 4.
    #[id = "base"]
    pub base: IntParam,
    #[id = "siren_mode"]
    pub siren_mode: EnumParam<SirenMode>,
    #[id = "beat"]
    pub beat: EnumParam<Beat>,
    /// In dB. 0 dB is the web app at 100%. Up to +12 dB, so the siren can sit on top of a mix.
    #[id = "siren_level"]
    pub siren_level: FloatParam,
    #[id = "siren_echo"]
    pub siren_echo: FloatParam,
    #[id = "siren"]
    pub siren: BoolParam,
    #[id = "drum"]
    pub drum: BoolParam,

    // The tape deck row of the echo. The web app does not have it. Its defaults leave the sound
    // of the web app alone.
    /// A gain on the echo input, up to +18 dB.
    #[id = "echo_drive"]
    pub echo_drive: FloatParam,
    /// The high-pass of the echo loop, in Hz.
    #[id = "echo_lo_cut"]
    pub echo_lo_cut: FloatParam,
    /// The low-pass of the echo loop, in Hz.
    #[id = "echo_hi_cut"]
    pub echo_hi_cut: FloatParam,
    /// Doubles the echo time.
    #[id = "echo_x2"]
    pub echo_x2: BoolParam,
    /// The echo time is Echo Note at the host tempo, not Echo Time.
    #[id = "echo_sync"]
    pub echo_sync: BoolParam,
    #[id = "echo_note"]
    pub echo_note: EnumParam<EchoNote>,
    /// The echo holds what it has, like a tape loop.
    #[id = "echo_loop"]
    pub echo_loop: BoolParam,
    /// The echo plays backwards.
    #[id = "echo_reverse"]
    pub echo_reverse: BoolParam,
}

fn way(name: &str) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -12.0, max: 12.0 })
        .with_step_size(0.1)
        .with_unit(" dB")
        .with_value_to_string(formatters::v2s_f32_rounded(1))
}

fn percent(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

/// At the bottom of its range, Siren Level is off.
pub const SIREN_LEVEL_OFF_DB: f32 = -40.0;
/// The web app's default Siren Level, 65%, in dB.
pub const SIREN_LEVEL_DEFAULT_DB: f32 = -3.741_733;

/// The Siren Level as the core reads it: 1 is the web app at 100%.
pub fn siren_gain(db: f32) -> f64 {
    if db <= SIREN_LEVEL_OFF_DB { 0.0 } else { 10f64.powf(db as f64 / 20.0) }
}

/// The text of a frequency: 150 Hz, 4.8 kHz.
pub fn hertz_text(hz: f32) -> String {
    if hz >= 1000.0 { format!("{:.1} kHz", hz / 1000.0) } else { format!("{hz:.0} Hz") }
}

/// A frequency from its text: "150", "150 Hz", "4.8 kHz" or "4.8k".
pub fn hertz_from_text(text: &str) -> Option<f32> {
    let text = text.trim().to_ascii_lowercase();
    let text = text.trim_end_matches("hz").trim_end();
    match text.strip_suffix('k') {
        Some(kilo) => kilo.trim_end().parse::<f32>().ok().map(|v| v * 1000.0),
        None => text.parse().ok(),
    }
}

/// A filter of the echo loop, in whole Hz. More of the knob goes to the low frequencies.
fn cut(name: &str, default: f64, min: f32, max: f32, skew: f32) -> FloatParam {
    let range = FloatRange::Skewed { min, max, factor: FloatRange::skew_factor(skew) };
    FloatParam::new(name, default as f32, range)
        .with_step_size(1.0)
        .with_value_to_string(Arc::new(hertz_text))
        .with_string_to_value(Arc::new(hertz_from_text))
}

/// The text of a Sweep step: Off, 70 Hz ... 7.5 kHz.
pub fn sweep_text(step: i32) -> String {
    let f = SWEEP_STEPS[step.clamp(0, 10) as usize];
    if f == 0.0 {
        "Off".into()
    } else if f >= 1000.0 {
        format!("{} kHz", f / 1000.0)
    } else {
        format!("{f} Hz")
    }
}

impl Default for TowerParams {
    fn default() -> Self {
        let defaults = State::default();
        let ms = (state::echo_seconds(defaults.time) * 1000.0) as f32;
        TowerParams {
            sub: way("Sub"),
            bass: way("Bass"),
            mid: way("Mid"),
            high: way("High"),
            tweet: way("Tweet"),
            kill_sub: BoolParam::new("Kill Sub", false),
            kill_bass: BoolParam::new("Kill Bass", false),
            kill_mid: BoolParam::new("Kill Mid", false),
            kill_high: BoolParam::new("Kill High", false),
            kill_tweet: BoolParam::new("Kill Tweet", false),
            growl: percent("Growl", 0.0),
            sweep: IntParam::new("Sweep", 0, IntRange::Linear { min: 0, max: 10 })
                .with_value_to_string(Arc::new(sweep_text))
                .with_string_to_value(Arc::new(|text| {
                    let text = text.trim();
                    (0..=10)
                        .find(|&s| sweep_text(s).eq_ignore_ascii_case(text))
                        .or_else(|| text.parse().ok())
                })),
            echo_send: percent("Echo", defaults.echo_send as f32),
            send: BoolParam::new("Send", false),
            repeat: percent("Repeat", defaults.repeat as f32),
            echo_time: FloatParam::new(
                "Echo Time",
                ms,
                FloatRange::Linear { min: 40.0, max: 420.0 },
            )
            .with_unit(" ms")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),
            erase: BoolParam::new("Erase", false),
            echo_level: percent("Echo Level", defaults.echo_level as f32),
            crash: BoolParam::new("Crash", false),
            base: IntParam::new(
                "Base",
                defaults.base as i32 + 1,
                IntRange::Linear { min: 1, max: 4 },
            ),
            siren_mode: EnumParam::new("Siren Mode", SirenMode::Wail),
            beat: EnumParam::new("Beat", Beat::Two),
            siren_level: FloatParam::new(
                "Siren Level",
                SIREN_LEVEL_DEFAULT_DB,
                FloatRange::Linear { min: SIREN_LEVEL_OFF_DB, max: 12.0 },
            )
            .with_step_size(0.1)
            .with_unit(" dB")
            .with_value_to_string(Arc::new(|db| {
                if db <= SIREN_LEVEL_OFF_DB { "Off".into() } else { format!("{db:.1}") }
            })),
            siren_echo: percent("Siren Echo", defaults.siren_send as f32),
            siren: BoolParam::new("Siren", false),
            drum: BoolParam::new("Drum", false),
            echo_drive: percent("Echo Drive", defaults.drive as f32),
            echo_lo_cut: cut("Echo Lo Cut", defaults.lo_cut, 40.0, 2000.0, -1.5),
            echo_hi_cut: cut("Echo Hi Cut", defaults.hi_cut, 500.0, 12000.0, -1.0),
            echo_x2: BoolParam::new("Echo x2", false),
            echo_sync: BoolParam::new("Echo Sync", false),
            echo_note: EnumParam::new("Echo Note", EchoNote::N8D),
            echo_loop: BoolParam::new("Echo Loop", false),
            echo_reverse: BoolParam::new("Echo Reverse", false),
        }
    }
}

impl TowerParams {
    /// The controls as the sound engine reads them. The tempo is the default of the core: the
    /// caller sets the host tempo.
    pub fn to_state(&self) -> State {
        let level = |p: &FloatParam| 0.5 + p.value() as f64 / 24.0;
        State {
            levels: [&self.sub, &self.bass, &self.mid, &self.high, &self.tweet].map(level),
            killed: [
                &self.kill_sub,
                &self.kill_bass,
                &self.kill_mid,
                &self.kill_high,
                &self.kill_tweet,
            ]
            .map(|p| p.value()),
            repeat: self.repeat.value() as f64,
            time: echo_time_from_seconds(self.echo_time.value() as f64 / 1000.0),
            sound: match self.siren_mode.value() {
                SirenMode::Wail => Sound::Wail,
                SirenMode::Pulse => Sound::Pulse,
                SirenMode::TwoTone => Sound::TwoTone,
                SirenMode::Fall => Sound::Fall,
            },
            base: (self.base.value() - 1).clamp(0, 3) as usize,
            beat: match self.beat.value() {
                Beat::One => 0,
                Beat::Two => 1,
                Beat::Three => 2,
                Beat::Off => BEAT_OFF,
            },
            siren_level: siren_gain(self.siren_level.value()),
            siren_send: self.siren_echo.value() as f64,
            growl: self.growl.value() as f64,
            sweep: self.sweep.value().clamp(0, 10) as usize,
            echo_send: self.echo_send.value() as f64,
            echo_level: self.echo_level.value() as f64,
            echo_on: self.send.value(),
            erase_on: self.erase.value(),
            siren_on: self.siren.value(),
            drum_on: self.drum.value(),
            crash: self.crash.value(),
            drive: self.echo_drive.value() as f64,
            lo_cut: self.echo_lo_cut.value() as f64,
            hi_cut: self.echo_hi_cut.value() as f64,
            double: self.echo_x2.value(),
            sync: self.echo_sync.value(),
            note: self.echo_note.value() as usize,
            tempo: State::default().tempo,
            loop_on: self.echo_loop.value(),
            reverse_on: self.echo_reverse.value(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use control_tower_core::state::{HI_CUT_HZ, LO_CUT_HZ};

    #[test]
    fn the_defaults_are_those_of_the_web_app() {
        let got = TowerParams::default().to_state();
        let want = State::default();
        // The parameters hold f32, so compare the knob values with a small tolerance.
        let knobs = |s: &State| {
            [s.repeat, s.time, s.siren_level, s.siren_send, s.growl, s.echo_send, s.echo_level]
                .into_iter()
                .chain(s.levels)
                .collect::<Vec<_>>()
        };
        for (g, w) in knobs(&got).iter().zip(knobs(&want)) {
            assert!((g - w).abs() < 1e-6, "{g} is not {w}");
        }
        let rest = |s: &State| (s.killed, s.sound, s.base, s.beat, s.sweep, s.echo_on, s.crash);
        assert_eq!(rest(&got), rest(&want));
        // The tape deck row must be exact, so that the echo stays that of the web app.
        let deck =
            |s: &State| (s.drive, s.lo_cut, s.hi_cut, s.double, s.sync, s.note, s.tempo, s.loop_on);
        assert_eq!(deck(&got), deck(&want));
        assert_eq!(got.reverse_on, want.reverse_on);
        assert_eq!((want.drive, want.lo_cut, want.hi_cut), (0.0, LO_CUT_HZ, HI_CUT_HZ));
        assert_eq!(got.echo_seconds(), state::echo_seconds(got.time));
    }

    #[test]
    fn the_notes_follow_the_order_of_the_core() {
        use control_tower_core::state::NOTE_NAMES;
        let names = EchoNote::variants();
        assert_eq!(names.len(), NOTE_NAMES.len());
        for (name, want) in names.iter().zip(NOTE_NAMES) {
            assert_eq!(*name, want);
        }
        assert_eq!(EchoNote::N2 as usize, NOTE_NAMES.len() - 1);
    }

    #[test]
    fn a_frequency_reads_and_parses() {
        assert_eq!(hertz_text(150.0), "150 Hz");
        assert_eq!(hertz_text(4800.0), "4.8 kHz");
        assert_eq!(hertz_from_text("150 Hz"), Some(150.0));
        assert_eq!(hertz_from_text("4.8 kHz"), Some(4800.0));
        assert_eq!(hertz_from_text("2k"), Some(2000.0));
        assert_eq!(hertz_from_text("900"), Some(900.0));
    }

    #[test]
    fn sweep_steps_read_as_the_web_app_shows_them() {
        assert_eq!(sweep_text(0), "Off");
        assert_eq!(sweep_text(1), "70 Hz");
        assert_eq!(sweep_text(10), "7.5 kHz");
    }

    #[test]
    fn siren_level_reaches_12_db_above_the_web_app() {
        assert!((siren_gain(SIREN_LEVEL_DEFAULT_DB) - 0.65).abs() < 1e-4, "the default is 65%");
        assert_eq!(siren_gain(0.0), 1.0, "0 dB is the web app at 100%");
        assert!((siren_gain(12.0) - 3.981).abs() < 1e-3);
        assert_eq!(siren_gain(SIREN_LEVEL_OFF_DB), 0.0);
    }
}
