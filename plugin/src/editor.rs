//! The plugin window: builds the [`Model`] from the host parameters, draws the [`View`], and turns
//! its actions into parameter gestures that the host can record.
//!
//! The editor also holds the language of the window. It reads it from the preference file when
//! the window opens, and writes it when the user picks another one.

use crate::i18n::Lang;
use crate::params::TowerParams;
use crate::view::{Action, Control, Model, View};
use crate::{Meters, WAKE_BAND, WAKE_ECHO};
use crate::{prefs, presets};
use control_tower_core::State;
use nice_plug::context::gui::{GuiContext, ParamSetter};
use nice_plug::prelude::Param;
use nice_plug_egui::NiceEguiApp;
use std::sync::Arc;
use std::time::Duration;

/// Run `$body` with `$p` bound to the host parameter of a [`Control`].
macro_rules! with_param {
    ($params:expr, $c:expr, $p:ident => $body:expr) => {{
        let ps = &$params;
        match $c {
            Control::Sub => {
                let $p = &ps.sub;
                $body
            }
            Control::Bass => {
                let $p = &ps.bass;
                $body
            }
            Control::Mid => {
                let $p = &ps.mid;
                $body
            }
            Control::High => {
                let $p = &ps.high;
                $body
            }
            Control::Tweet => {
                let $p = &ps.tweet;
                $body
            }
            Control::KillSub => {
                let $p = &ps.kill_sub;
                $body
            }
            Control::KillBass => {
                let $p = &ps.kill_bass;
                $body
            }
            Control::KillMid => {
                let $p = &ps.kill_mid;
                $body
            }
            Control::KillHigh => {
                let $p = &ps.kill_high;
                $body
            }
            Control::KillTweet => {
                let $p = &ps.kill_tweet;
                $body
            }
            Control::Growl => {
                let $p = &ps.growl;
                $body
            }
            Control::Sweep => {
                let $p = &ps.sweep;
                $body
            }
            Control::EchoSend => {
                let $p = &ps.echo_send;
                $body
            }
            Control::Send => {
                let $p = &ps.send;
                $body
            }
            Control::Repeat => {
                let $p = &ps.repeat;
                $body
            }
            Control::EchoTime => {
                let $p = &ps.echo_time;
                $body
            }
            Control::Erase => {
                let $p = &ps.erase;
                $body
            }
            Control::EchoLevel => {
                let $p = &ps.echo_level;
                $body
            }
            Control::Crash => {
                let $p = &ps.crash;
                $body
            }
            Control::Base => {
                let $p = &ps.base;
                $body
            }
            Control::SirenMode => {
                let $p = &ps.siren_mode;
                $body
            }
            Control::Beat => {
                let $p = &ps.beat;
                $body
            }
            Control::SirenLevel => {
                let $p = &ps.siren_level;
                $body
            }
            Control::SirenEcho => {
                let $p = &ps.siren_echo;
                $body
            }
            Control::Siren => {
                let $p = &ps.siren;
                $body
            }
            Control::Drum => {
                let $p = &ps.drum;
                $body
            }
            Control::Drive => {
                let $p = &ps.echo_drive;
                $body
            }
            Control::LoCut => {
                let $p = &ps.echo_lo_cut;
                $body
            }
            Control::HiCut => {
                let $p = &ps.echo_hi_cut;
                $body
            }
            Control::Double => {
                let $p = &ps.echo_x2;
                $body
            }
            Control::Sync => {
                let $p = &ps.echo_sync;
                $body
            }
            Control::EchoNote => {
                let $p = &ps.echo_note;
                $body
            }
            Control::Loop => {
                let $p = &ps.echo_loop;
                $body
            }
            Control::Reverse => {
                let $p = &ps.echo_reverse;
                $body
            }
        }
    }};
}

/// What the window shows of the sound: the level of each way and of the echo, 0 to 1, the host
/// tempo in beats per minute, and the length of the tape loop in seconds, 0 while Loop is off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readings {
    pub meters: [f32; 5],
    pub echo: f32,
    pub tempo: f32,
    pub tape: f32,
}

impl Default for Readings {
    fn default() -> Self {
        Readings { meters: [0.0; 5], echo: 0.0, tempo: State::default().tempo as f32, tape: 0.0 }
    }
}

/// The model of the window, read from the host parameters, in a language.
pub fn model(params: &TowerParams, readings: Readings, lang: Lang) -> Model {
    let state = State { tempo: readings.tempo as f64, ..params.to_state() };
    Model {
        values: Control::ALL.map(|c| with_param!(params, c, p => p.modulated_normalized_value())),
        texts: Control::ALL.map(|c| with_param!(params, c, p => p.to_string())),
        meters: readings.meters,
        echo_meter: readings.echo,
        echo_seconds: state.echo_seconds() as f32,
        tempo: readings.tempo,
        loop_seconds: (readings.tape > 0.0).then_some(readings.tape),
        preset: presets::current(params),
        lang,
    }
}

pub struct TowerEditor {
    params: Arc<TowerParams>,
    meters: Arc<Meters>,
    gui: Option<GuiContext>,
    view: View,
    /// Gestures begun and not yet ended.
    open: Vec<Control>,
    /// The meter levels shown, which fall back slowly.
    shown: [f32; 5],
    /// The echo level shown on the dial, which falls back as slowly.
    echo_shown: f32,
    /// The language of the window.
    lang: Lang,
}

impl TowerEditor {
    pub fn new(params: Arc<TowerParams>, meters: Arc<Meters>) -> Self {
        TowerEditor {
            params,
            meters,
            gui: None,
            view: View::default(),
            open: Vec::new(),
            shown: [0.0; 5],
            echo_shown: 0.0,
            lang: Lang::default(),
        }
    }

    fn apply(&mut self, setter: &ParamSetter, action: Action) {
        let params = &self.params;
        match action {
            Action::Begin(c) => {
                with_param!(params, c, p => setter.begin_set_parameter(p));
                self.open.push(c);
            }
            Action::Set(c, v) => with_param!(params, c, p => setter.set_parameter_normalized(p, v)),
            Action::End(c) => {
                with_param!(params, c, p => setter.end_set_parameter(p));
                self.open.retain(|&o| o != c);
            }
            Action::Reset(c) => with_param!(params, c, p => {
                setter.begin_set_parameter(p);
                setter.set_parameter_normalized(p, p.default_normalized_value());
                setter.end_set_parameter(p);
            }),
            Action::Preset(i) => {
                if let Some(preset) = presets::PRESETS.get(i) {
                    preset.apply(params, setter);
                }
            }
            Action::Language(lang) => {
                self.lang = lang;
                prefs::remember(lang);
            }
        }
    }

    /// What the dial and the meters show now, and whether something still moves.
    fn read(&mut self) -> (Readings, bool) {
        let (peaks, echo_peak) = (self.meters.take(), self.meters.take_echo());
        self.echo_shown = echo_level(echo_peak).max(self.echo_shown * 0.76);
        let state = self.params.to_state();
        for (i, peak) in peaks.into_iter().enumerate() {
            let level = meter_level(i, peak, state.levels[i] as f32, state.killed[i]);
            // The web app lets a meter fall by 0.76 a frame, at 30 frames a second.
            self.shown[i] = level.max(self.shown[i] * 0.76);
        }
        // Something moves while there is sound, and while a meter still falls back.
        let loud =
            peaks.iter().any(|peak| *peak >= WAKE_BAND / 2.0) || echo_peak >= WAKE_ECHO / 2.0;
        let falling = self.shown.iter().chain([&self.echo_shown]).any(|level| *level > 0.004);
        if !falling {
            (self.shown, self.echo_shown) = ([0.0; 5], 0.0);
        }
        let readings = Readings {
            meters: self.shown,
            echo: self.echo_shown,
            tempo: self.meters.tempo(),
            tape: self.meters.tape(),
        };
        (readings, loud || falling)
    }
}

/// The meter level of a way, as `readMeter()` in the web app computes it. The web app reads the
/// loudest FFT bin of the way, in bytes from -100 dB to -30 dB. For a sine of peak `peak`, that bin
/// is about `0.21 * peak`.
pub fn meter_level(way: usize, peak: f32, level: f32, killed: bool) -> f32 {
    const SCALE: [f32; 5] = [1.15, 1.4, 1.25, 1.75, 2.4];
    if killed {
        return 0.0;
    }
    let db = 20.0 * (peak.max(1e-6) * 0.21).log10();
    let byte = ((db + 100.0) / 70.0).clamp(0.0, 1.0);
    let f = ((byte - 0.25) * SCALE[way]).clamp(0.0, 1.0);
    (f * (0.45 + 1.1 * level)).min(1.0)
}

/// The echo level on the dial, 0 to 1, from the peak of the echo. The scale runs over 42 dB and
/// ends at -6 dB, which is where the clip of the echo loop holds the sound.
pub fn echo_level(peak: f32) -> f32 {
    let db = 20.0 * peak.max(1e-6).log10();
    ((db + 48.0) / 42.0).clamp(0.0, 1.0)
}

impl NiceEguiApp for TowerEditor {
    fn build(
        &mut self,
        egui_ctx: egui::Context,
        nice_gui_ctx: GuiContext,
        _frame: &mut nice_plug_egui::Frame,
    ) -> Result<(), nice_plug_egui::baseview::HandlerError> {
        crate::view::theme::install(&egui_ctx);
        // The textures of the last window belong to its context, which is gone.
        self.view.forget_textures();
        self.gui = Some(nice_gui_ctx);
        // Another window of the plugin may have changed the language since this one last closed.
        self.lang = prefs::language();
        Ok(())
    }

    fn editor_closed(&mut self) {
        // Let go of any button still held, so the siren does not sound on with no window.
        if let Some(gui) = self.gui.take() {
            let setter = gui.param_setter();
            for c in std::mem::take(&mut self.open) {
                with_param!(self.params, c, p => {
                    if matches!(c, Control::Erase | Control::Crash | Control::Siren | Control::Drum) {
                        setter.set_parameter_normalized(p, 0.0);
                    }
                    setter.end_set_parameter(p);
                });
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut nice_plug_egui::Frame) {
        let (readings, moving) = self.read();
        let model = model(&self.params, readings, self.lang);
        let actions = self.view.show(ui, &model);
        if let Some(gui) = self.gui.clone() {
            let setter = gui.param_setter();
            for action in actions {
                self.apply(&setter, action);
            }
        }
        // Draw 30 frames a second only while a meter moves. At rest, the window draws again when
        // the mouse acts on it, when a parameter changes, or when the audio thread wakes it.
        self.meters.set_drawing(moving);
        if moving {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
    }
}
