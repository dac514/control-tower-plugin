//! The echo presets: eight voicings of the echo, to start from. The web app has no presets.
//!
//! A preset is not a parameter and it is not saved. A press sets the echo parameters as ordinary
//! gestures, so a host can record them. The window lights the key of a preset while the
//! parameters still match it.
//!
//! A preset sets Repeat, the echo time, Sync, x2, Drive, Lo Cut and Hi Cut. It never touches the
//! levels, Send, Loop, Reverse, Erase, the preamp or the siren.

use crate::params::{EchoNote, TowerParams};
use control_tower_core::State;
use control_tower_core::state::echo_time_from_seconds;
use nice_plug::context::gui::ParamSetter;
use nice_plug::prelude::{Enum, Param};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preset {
    /// Its name in the code and in the tests. The window takes the name on the key and the
    /// hint from `crate::i18n`, by the place of the preset in [`PRESETS`].
    pub name: &'static str,
    /// 0 to 1.
    pub repeat: f32,
    /// What sets the echo time: Echo Time in ms, or Sync with a note.
    pub time: Time,
    pub x2: bool,
    /// 0 to 1.
    pub drive: f32,
    /// In Hz.
    pub lo_cut: f32,
    pub hi_cut: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Time {
    Free(f32),
    Sync(EchoNote),
}

pub const PRESETS: [Preset; 8] = [
    Preset {
        name: "Original",
        repeat: 0.6,
        time: Time::Free(332.6),
        x2: false,
        drive: 0.0,
        lo_cut: 150.0,
        hi_cut: 4800.0,
    },
    Preset {
        name: "Thin",
        repeat: 0.78,
        time: Time::Sync(EchoNote::N8D),
        x2: false,
        drive: 0.4,
        lo_cut: 800.0,
        hi_cut: 7000.0,
    },
    Preset {
        name: "Grit",
        repeat: 0.7,
        time: Time::Sync(EchoNote::N4),
        x2: false,
        drive: 0.9,
        lo_cut: 350.0,
        hi_cut: 3500.0,
    },
    Preset {
        name: "Radio",
        repeat: 0.82,
        time: Time::Sync(EchoNote::N8),
        x2: false,
        drive: 0.65,
        lo_cut: 1300.0,
        hi_cut: 3200.0,
    },
    Preset {
        name: "Slap",
        repeat: 0.1,
        time: Time::Free(110.0),
        x2: false,
        drive: 0.3,
        lo_cut: 200.0,
        hi_cut: 8000.0,
    },
    Preset {
        name: "Dark",
        repeat: 0.7,
        time: Time::Sync(EchoNote::N4),
        x2: true,
        drive: 0.25,
        lo_cut: 80.0,
        hi_cut: 3000.0,
    },
    Preset {
        name: "Triplet",
        repeat: 0.74,
        time: Time::Sync(EchoNote::N4T),
        x2: false,
        drive: 0.45,
        lo_cut: 500.0,
        hi_cut: 5500.0,
    },
    Preset {
        name: "Wash",
        repeat: 0.92,
        time: Time::Sync(EchoNote::N8D),
        x2: false,
        drive: 0.55,
        lo_cut: 600.0,
        hi_cut: 4200.0,
    },
];

/// Set one parameter as one gesture.
fn set<P: Param>(setter: &ParamSetter, param: &P, value: P::Plain) {
    setter.begin_set_parameter(param);
    setter.set_parameter(param, value);
    setter.end_set_parameter(param);
}

impl Preset {
    /// Whether the echo parameters are those of this preset. With Sync on, Echo Time does not
    /// count, and with Sync off the note does not.
    pub fn matches(&self, p: &TowerParams) -> bool {
        let near = |a: f32, b: f32, tolerance: f32| (a - b).abs() <= tolerance;
        let time = match self.time {
            Time::Free(ms) => !p.echo_sync.value() && near(p.echo_time.value(), ms, 0.5),
            Time::Sync(note) => p.echo_sync.value() && p.echo_note.value() == note,
        };
        time && p.echo_x2.value() == self.x2
            && near(p.repeat.value(), self.repeat, 0.005)
            && near(p.echo_drive.value(), self.drive, 0.005)
            && near(p.echo_lo_cut.value(), self.lo_cut, 1.0)
            && near(p.echo_hi_cut.value(), self.hi_cut, 1.0)
    }

    /// Set the echo parameters, each as one gesture.
    pub fn apply(&self, p: &TowerParams, setter: &ParamSetter) {
        match self.time {
            Time::Free(ms) => {
                set(setter, &p.echo_sync, false);
                set(setter, &p.echo_time, ms);
            }
            Time::Sync(note) => {
                set(setter, &p.echo_sync, true);
                set(setter, &p.echo_note, note);
            }
        }
        set(setter, &p.echo_x2, self.x2);
        set(setter, &p.repeat, self.repeat);
        set(setter, &p.echo_drive, self.drive);
        set(setter, &p.echo_lo_cut, self.lo_cut);
        set(setter, &p.echo_hi_cut, self.hi_cut);
    }

    /// The controls of the core with this preset, at the defaults for the rest.
    pub fn state(&self) -> State {
        let defaults = State::default();
        let (time, sync, note) = match self.time {
            Time::Free(ms) => (echo_time_from_seconds(ms as f64 / 1000.0), false, defaults.note),
            Time::Sync(note) => (defaults.time, true, note.to_index()),
        };
        State {
            repeat: self.repeat as f64,
            time,
            sync,
            note,
            double: self.x2,
            drive: self.drive as f64,
            lo_cut: self.lo_cut as f64,
            hi_cut: self.hi_cut as f64,
            ..defaults
        }
    }
}

/// The preset that the echo parameters match now, if any.
pub fn current(params: &TowerParams) -> Option<usize> {
    PRESETS.iter().position(|preset| preset.matches(params))
}

#[cfg(test)]
mod tests {
    use super::*;
    use control_tower_core::echo::{Echo, Settings};
    use control_tower_core::webaudio::{Biquad, Kind, Rng};
    use nice_plug::params::InternalParamMut;

    const SR: f64 = 48000.0;

    fn preset(name: &str) -> Preset {
        *PRESETS.iter().find(|p| p.name == name).unwrap()
    }

    /// The echo of a preset at 120 BPM: a burst of noise of 60 ms at `amp`, then `seconds` of
    /// its echo.
    fn echo(preset: &Preset, amp: f64, seconds: f64) -> (Vec<f64>, f64) {
        let state = preset.state();
        let time = state.echo_seconds();
        let mut e = Echo::new(SR);
        let settings = Settings {
            drive: state.drive,
            lo_cut: state.lo_cut,
            hi_cut: state.echo_hi_cut(),
            ..Settings::web_app(time, state.repeat)
        };
        e.update(settings, 0.0);
        let mut rng = Rng::new(7);
        let out = (0..(seconds * SR) as usize)
            .map(|n| {
                let t = n as f64 / SR;
                e.process(if t < 0.06 { amp * (2.0 * rng.float() - 1.0) } else { 0.0 }, t)
            })
            .collect();
        (out, time)
    }

    fn rms(v: &[f64]) -> f64 {
        (v.iter().map(|x| x * x).sum::<f64>() / v.len().max(1) as f64).sqrt()
    }

    fn span(v: &[f64], from: f64, to: f64) -> &[f64] {
        &v[(from * SR) as usize..(to * SR) as usize]
    }

    /// The level of repeat `n` above 1 kHz over its level below, in dB.
    fn balance(out: &[f64], time: f64, n: usize) -> f64 {
        let split = |kind: Kind| {
            let mut filters = [Biquad::new(kind, 1000.0, -3.0, SR); 2];
            out.iter()
                .map(|&x| {
                    let once = filters[0].process(x);
                    filters[1].process(once)
                })
                .collect::<Vec<f64>>()
        };
        let from = n as f64 * time;
        let level = |v: &[f64]| rms(span(v, from, from + 0.1));
        20.0 * (level(&split(Kind::Highpass)) / level(&split(Kind::Lowpass))).log10()
    }

    #[test]
    fn the_first_preset_is_the_defaults() {
        let params = TowerParams::default();
        assert_eq!(PRESETS[0].name, "Original");
        assert_eq!(current(&params), Some(0));
        let (state, defaults) = (PRESETS[0].state(), State::default());
        // The preset holds f32 values, so the two knobs are close and the rest is equal.
        assert!((state.time - defaults.time).abs() < 1e-4);
        assert!((state.repeat - defaults.repeat).abs() < 1e-6);
        assert_eq!(State { time: defaults.time, repeat: defaults.repeat, ..state }, defaults);
    }

    #[test]
    fn every_preset_is_in_range_and_matches_only_itself() {
        let params = TowerParams::default();
        for (i, preset) in PRESETS.iter().enumerate() {
            assert!((0.0..=1.0).contains(&preset.repeat), "{}", preset.name);
            assert!((0.0..=1.0).contains(&preset.drive), "{}", preset.name);
            assert!((40.0..=2000.0).contains(&preset.lo_cut), "{}", preset.name);
            assert!((500.0..=12000.0).contains(&preset.hi_cut), "{}", preset.name);
            assert!(preset.lo_cut < preset.hi_cut, "{}", preset.name);
            if let Time::Free(ms) = preset.time {
                assert!((40.0..=420.0).contains(&ms), "{}", preset.name);
            }
            // Set the parameters as a host would, then look for the preset.
            let (sync, ms, note) = match preset.time {
                Time::Free(ms) => (false, ms, params.echo_note.value()),
                Time::Sync(note) => (true, params.echo_time.value(), note),
            };
            unsafe {
                params.echo_sync._internal_set_plain_value(sync);
                params.echo_time._internal_set_plain_value(ms);
                params.echo_note._internal_set_plain_value(note);
                params.echo_x2._internal_set_plain_value(preset.x2);
                params.repeat._internal_set_plain_value(preset.repeat);
                params.echo_drive._internal_set_plain_value(preset.drive);
                params.echo_lo_cut._internal_set_plain_value(preset.lo_cut);
                params.echo_hi_cut._internal_set_plain_value(preset.hi_cut);
            }
            assert_eq!(current(&params), Some(i), "{}", preset.name);
            let matches = PRESETS.iter().filter(|p| p.matches(&params)).count();
            assert_eq!(matches, 1, "{} looks like another preset", preset.name);
        }
        unsafe { params.echo_drive._internal_set_plain_value(0.123) };
        assert_eq!(current(&params), None, "a moved knob leaves every preset");
    }

    #[test]
    fn every_preset_stays_bounded() {
        for preset in &PRESETS {
            let (out, _) = echo(preset, 0.9, 12.0);
            let peak = out.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            assert!(peak <= 0.6, "{} reaches {peak}", preset.name);
        }
    }

    #[test]
    fn each_preset_sounds_as_its_hint_says() {
        let original = echo(&preset("Original"), 0.2, 4.0);
        let dark_first = balance(&original.0, original.1, 1);
        assert!(balance(&original.0, original.1, 4) < dark_first, "Original gets darker");

        // Thin and Radio climb: each repeat has less below 1 kHz than the one before.
        for name in ["Thin", "Radio"] {
            let (out, time) = echo(&preset(name), 0.2, 4.0);
            let steps: Vec<f64> = (1..=5).map(|n| balance(&out, time, n)).collect();
            assert!(steps.windows(2).all(|w| w[1] > w[0]), "{name}: {steps:?}");
            assert!(steps[4] - steps[0] > 3.0, "{name}: {steps:?}");
            assert!(steps[0] > dark_first + 5.0, "{name} starts thinner than Original");
        }

        // Grit is much louder than Original on a quiet sound.
        let quiet = |name: &str| {
            let (out, time) = echo(&preset(name), 0.05, 2.0);
            rms(span(&out, time, time + 0.1))
        };
        assert!(quiet("Grit") > 3.0 * quiet("Original"), "Grit is not loud");

        // Slap is gone after its first repeats.
        let (out, time) = echo(&preset("Slap"), 0.2, 2.0);
        assert!(rms(span(&out, 1.0, 2.0)) < 0.01 * rms(span(&out, time, time + 0.1)), "Slap rings");

        // Dark has less above 1 kHz than Original, and its echo time is doubled.
        let (out, time) = echo(&preset("Dark"), 0.2, 6.0);
        assert!((time - 1.0).abs() < 1e-9, "a quarter note with x2 at 120 BPM is 1 s");
        assert!(balance(&out, time, 1) < dark_first - 3.0, "Dark is not dark");

        // Triplet lands on the quarter note triplet.
        assert!((preset("Triplet").state().echo_seconds() - 1.0 / 3.0).abs() < 1e-9);

        // Wash still rings long after Original has gone.
        let late = |name: &str| rms(span(&echo(&preset(name), 0.2, 12.0).0, 10.0, 12.0));
        assert!(late("Wash") > 100.0 * late("Original"), "Wash does not hang on");
    }
}
