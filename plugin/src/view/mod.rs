//! The Control Tower window, drawn as the web app draws it: a dark preamp panel above a silver
//! effects panel, like a piece of 1970s hi-fi. The layout follows the CSS grid of the web app
//! (`reference/tower.css`) at its full width of 1290 layout units.
//!
//! The silver panel has a second row that the web app does not have: the tape deck row of the
//! echo, with Drive, Lo Cut, Hi Cut, x2, Sync, Loop, Reverse and a tuner dial. Under it runs a strip of
//! preset keys, like the station keys of a receiver.
//!
//! The last key of that strip is the [i] key. It opens the about dialogue (see [`about`]), which
//! is the only part of the window that appears and goes away.
//!
//! The view reads a [`Model`] and returns [`Action`]s. It holds no plugin types, so the render test
//! can draw it without a host. Its text comes from [`crate::i18n`], in the language of the model.

mod about;
mod controls;
mod paint;
pub mod theme;

use crate::i18n::Lang;
use crate::presets::PRESETS;
use controls::{
    Press, Ring, TipText, Unit, dial, fader, flat_key, key, knob, label, switch, trigger,
};
use egui::Color32;
use egui::{Pos2, Rect, Stroke, TextureHandle, Ui, pos2, vec2};
use theme::{BG, FG, GREEN, MUTED, RED, WAYS, fg, pu, white};

/// The size of the tower in layout units.
const TOWER_W: f32 = 1290.0;
const TOWER_H: f32 = 460.0;

/// The window size, in logical pixels.
pub const WIDTH: f32 = TOWER_W * theme::PU;
pub const HEIGHT: f32 = TOWER_H * theme::PU;

/// Every host parameter, in the order of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Sub,
    Bass,
    Mid,
    High,
    Tweet,
    KillSub,
    KillBass,
    KillMid,
    KillHigh,
    KillTweet,
    Growl,
    Sweep,
    EchoSend,
    Send,
    Repeat,
    EchoTime,
    Erase,
    EchoLevel,
    Crash,
    Base,
    SirenMode,
    Beat,
    SirenLevel,
    SirenEcho,
    Siren,
    Drum,
    Drive,
    LoCut,
    HiCut,
    Double,
    Sync,
    EchoNote,
    Loop,
    Reverse,
}

impl Control {
    pub const ALL: [Control; 34] = [
        Control::Sub,
        Control::Bass,
        Control::Mid,
        Control::High,
        Control::Tweet,
        Control::KillSub,
        Control::KillBass,
        Control::KillMid,
        Control::KillHigh,
        Control::KillTweet,
        Control::Growl,
        Control::Sweep,
        Control::EchoSend,
        Control::Send,
        Control::Repeat,
        Control::EchoTime,
        Control::Erase,
        Control::EchoLevel,
        Control::Crash,
        Control::Base,
        Control::SirenMode,
        Control::Beat,
        Control::SirenLevel,
        Control::SirenEcho,
        Control::Siren,
        Control::Drum,
        Control::Drive,
        Control::LoCut,
        Control::HiCut,
        Control::Double,
        Control::Sync,
        Control::EchoNote,
        Control::Loop,
        Control::Reverse,
    ];
    pub const COUNT: usize = Self::ALL.len();

    pub fn index(self) -> usize {
        self as usize
    }

    /// The steps of a stepped knob, or 0 for a smooth one.
    pub fn steps(self) -> u32 {
        match self {
            Control::Sweep | Control::EchoNote => 10,
            Control::Base | Control::SirenMode | Control::Beat => 3,
            _ => 0,
        }
    }
}

/// What the view reads each frame.
pub struct Model {
    /// The normalised value of each control, by [`Control::index`].
    pub values: [f32; Control::COUNT],
    /// The text of each value, as the host shows it.
    pub texts: [String; Control::COUNT],
    /// The level of each way, 0 to 1, for the meter ticks around its knob.
    pub meters: [f32; 5],
    /// The level of the echo, 0 to 1, for the ticks of the dial.
    pub echo_meter: f32,
    /// The real echo time in seconds, after x2, Sync and the tempo, for the pointer of the dial.
    pub echo_seconds: f32,
    /// The host tempo in beats per minute, for the notes of the dial.
    pub tempo: f32,
    /// The length of the tape loop in seconds, while Loop is on. One pass of the loop lasts
    /// `echo_seconds`.
    pub loop_seconds: Option<f32>,
    /// The echo preset that the parameters match now, if any. Its key is lit.
    pub preset: Option<usize>,
    /// The language of the labels, the tips and the about dialogue.
    pub lang: Lang,
}

/// What the user did this frame. A drag is one gesture, from `Begin` to `End`, so the host
/// records it as one change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Begin(Control),
    Set(Control, f32),
    End(Control),
    /// Back to the default value, as one gesture.
    Reset(Control),
    /// Set the echo to a preset, by its place in the list.
    Preset(usize),
    /// Show the window in a language, and remember it for the user.
    Language(Lang),
}

const WAY_KNOBS: [Control; 5] =
    [Control::Sub, Control::Bass, Control::Mid, Control::High, Control::Tweet];
const KILLS: [Control; 5] =
    [Control::KillSub, Control::KillBass, Control::KillMid, Control::KillHigh, Control::KillTweet];

/// The size of a knob, and the width of a way: a knob and its switch.
const KNOB: f32 = 64.0;
const WAY_W: f32 = KNOB + 5.0 + 30.0;

#[derive(Default)]
pub struct View {
    grain: Option<TextureHandle>,
    /// Whether the about dialogue is open.
    about_open: bool,
    /// What the about dialogue keeps between frames: its logo and its language list.
    about: about::About,
}

/// The three rows of groups, in layout units: the top of each row, and each group's left and
/// right.
const PREAMP_TOP: f32 = 10.0;
const EFFECTS_TOP: f32 = 140.0;
const DECK_TOP: f32 = 270.0;
const GROUP_H: f32 = 110.0;
const WAYS_GROUP: (f32, f32) = (20.0, 710.0);
const SHAPING_GROUP: (f32, f32) = (720.0, 990.0);
const SEND_GROUP: (f32, f32) = (1000.0, 1270.0);
const ECHO_GROUP: (f32, f32) = (20.0, 710.0);
const SIREN_GROUP: (f32, f32) = (720.0, 1270.0);
const TONE_GROUP: (f32, f32) = (20.0, 290.0);
const TIME_GROUP: (f32, f32) = (300.0, 500.0);
const TAPE_GROUP: (f32, f32) = (510.0, 710.0);
const DIAL_GROUP: (f32, f32) = (720.0, 1270.0);
/// The strip of preset keys under the three rows: its top, its height and its sides.
const PRESET_TOP: f32 = 400.0;
const PRESET_H: f32 = 50.0;
const PRESET_GROUP: (f32, f32) = (20.0, 1270.0);
/// The side of the [i] key, at the right end of the strip.
const INFO_KEY: f32 = 32.0;
/// The colours the tape keys light in. x2 and Sync share the green of Send, so the row shows
/// green, red and gold.
const LOOP_LIT: Color32 = RED;
const REVERSE_LIT: Color32 = WAYS[2];
/// The padding inside a group, at the sides and at the top.
const GROUP_PAD: f32 = 14.0;
const GROUP_PAD_TOP: f32 = 8.0;

impl View {
    /// A view with the about dialogue open, for the render test. `list` also opens its language
    /// list.
    pub fn with_about(list: bool) -> Self {
        View { about_open: true, about: about::About::with_list(list), ..View::default() }
    }

    /// Drop the textures. Each window that opens has an egui context of its own, and a texture of
    /// the last window does not exist in the new one. The next frame makes them again.
    pub fn forget_textures(&mut self) {
        self.grain = None;
        self.about.forget_logo();
    }

    pub fn show(&mut self, ui: &mut Ui, model: &Model) -> Vec<Action> {
        let strings = model.lang.strings();
        let names = &strings.labels;
        // Lay out from the window itself, not from the padded panel egui puts the root in.
        let origin = ui.ctx().content_rect().min;
        let at = |x: f32, y: f32| origin + vec2(pu(x), pu(y));
        let rect =
            |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(at(x, y), vec2(pu(w), pu(h)));
        let grain = self.grain.get_or_insert_with(|| paint::grain_texture(ui.ctx())).clone();
        self.paint_rack(ui, origin, &grain);

        let mut actions = Vec::new();
        let value = |c: Control| model.values[c.index()];
        let on = |c: Control| value(c) > 0.5;

        // The preamp: five ways, each a knob with its meter and a Kill switch.
        let top = PREAMP_TOP + GROUP_PAD_TOP;
        let (left, right) = WAYS_GROUP;
        let inner = (right - left) - 2.0 * GROUP_PAD;
        let gap = (inner - 5.0 * WAY_W) / 6.0;
        for (i, (&k, &kill)) in WAY_KNOBS.iter().zip(&KILLS).enumerate() {
            let x = left + GROUP_PAD + gap * (i + 1) as f32 + WAY_W * i as f32;
            let killed = on(kill);
            let lit = (model.meters[i] * 27.0).round() as usize;
            let opacity = if killed { 0.42 } else { 1.0 };
            let ring = Ring::Meter(lit, WAYS[i]);
            actions.extend(knob(
                ui,
                rect(x, top, KNOB, KNOB),
                model,
                k,
                ring,
                Unit::Preamp,
                opacity,
            ));
            actions.extend(switch(
                ui,
                rect(x + KNOB + 5.0, top + 1.0, 30.0, 62.0),
                model,
                kill,
                RED,
                false,
            ));
            let painter = ui.painter();
            let row = at(0.0, top + 72.0).y;
            let name_colour = if killed { MUTED } else { FG };
            label(
                painter,
                at(x + KNOB / 2.0, 0.0).x,
                row,
                names.ways[i],
                theme::medium(),
                name_colour,
            );
            let kill_colour = if killed { RED } else { MUTED };
            label(
                painter,
                at(x + KNOB + 5.0 + 15.0, 0.0).x,
                row,
                names.kill,
                theme::medium(),
                kill_colour,
            );
        }

        // Growl and Sweep.
        let (left, right) = SHAPING_GROUP;
        let gap = ((right - left) - 2.0 * GROUP_PAD - 2.0 * KNOB) / 3.0;
        let sweep_step = (value(Control::Sweep) * 10.0).round() as usize;
        let sweep_label =
            if sweep_step > 0 { model.texts[Control::Sweep.index()].as_str() } else { names.sweep };
        for (i, (c, ring, name)) in
            [(Control::Growl, Ring::Arc, names.growl), (Control::Sweep, Ring::Sweep, sweep_label)]
                .into_iter()
                .enumerate()
        {
            let x = left + GROUP_PAD + gap * (i + 1) as f32 + KNOB * i as f32;
            actions.extend(knob(
                ui,
                rect(x, top + 4.0, KNOB, KNOB),
                model,
                c,
                ring,
                Unit::Preamp,
                1.0,
            ));
            label(
                ui.painter(),
                at(x + KNOB / 2.0, 0.0).x,
                at(0.0, top + 72.0).y,
                name,
                theme::medium(),
                MUTED,
            );
        }

        // Echo and Send.
        let (left, right) = SEND_GROUP;
        let x = left + ((right - left) - WAY_W) / 2.0;
        actions.extend(knob(
            ui,
            rect(x, top, KNOB, KNOB),
            model,
            Control::EchoSend,
            Ring::Arc,
            Unit::Preamp,
            1.0,
        ));
        actions.extend(switch(
            ui,
            rect(x + KNOB + 5.0, top + 1.0, 30.0, 62.0),
            model,
            Control::Send,
            GREEN,
            true,
        ));
        let row = at(0.0, top + 72.0).y;
        label(ui.painter(), at(x + KNOB / 2.0, 0.0).x, row, names.echo, theme::medium(), FG);
        let send_colour = if on(Control::Send) { GREEN } else { MUTED };
        let send_x = at(x + KNOB + 20.0, 0.0).x;
        label(ui.painter(), send_x, row, names.send, theme::medium(), send_colour);

        // The echo: Repeat, the Echo Time fader, Erase, Level and Crash.
        let top = EFFECTS_TOP + GROUP_PAD_TOP;
        let row = at(0.0, top + 72.0).y;
        let ink = Unit::Effects.ink();
        let effects_label = |ui: &Ui, cx: f32, text: &str| {
            label(ui.painter(), at(cx, 0.0).x, row, text, theme::semibold(), ink)
        };
        let (left, right) = ECHO_GROUP;
        let x0 = left + GROUP_PAD;
        let cell = 50.0;
        let fader_w = (right - left) - 2.0 * GROUP_PAD - 2.0 * KNOB - 2.0 * cell - 4.0 * 10.0;
        actions.extend(knob(
            ui,
            rect(x0, top + 4.0, KNOB, KNOB),
            model,
            Control::Repeat,
            Ring::Arc,
            Unit::Effects,
            1.0,
        ));
        effects_label(ui, x0 + KNOB / 2.0, names.repeat);
        let fx = x0 + KNOB + 10.0;
        // With Sync on, the fader picks a note: one for each of its eleven marks.
        let time_control = if on(Control::Sync) { Control::EchoNote } else { Control::EchoTime };
        let time = format!("{} {}", names.echo_time, model.texts[time_control.index()]);
        actions.extend(fader(
            ui,
            rect(fx, top + 3.0, fader_w, 72.0),
            model,
            time_control,
            [names.fast, &time, names.slow],
            ink,
        ));
        let ex = fx + fader_w + 10.0 + cell / 2.0;
        actions.extend(key(
            ui,
            rect(ex - 17.0, top + 19.0, 34.0, 34.0),
            model,
            Control::Erase,
            Press::Hold,
            Color32::WHITE,
        ));
        effects_label(ui, ex, names.erase);
        let lx = ex + cell / 2.0 + 10.0;
        actions.extend(knob(
            ui,
            rect(lx, top + 4.0, KNOB, KNOB),
            model,
            Control::EchoLevel,
            Ring::Arc,
            Unit::Effects,
            1.0,
        ));
        effects_label(ui, lx + KNOB / 2.0, names.level);
        let cx = lx + KNOB + 10.0 + cell / 2.0;
        actions.extend(trigger(
            ui,
            rect(cx - 21.0, top + 15.0, 42.0, 42.0),
            model,
            Control::Crash,
            FG,
        ));
        effects_label(ui, cx, names.crash);

        // The siren and the drum.
        let (left, right) = SIREN_GROUP;
        let gap = ((right - left) - 2.0 * GROUP_PAD - 5.0 * KNOB - 2.0 * cell) / 6.0;
        let mut x = left + GROUP_PAD;
        let beat_steps = ["1", "2", "3", names.off];
        let stepped: [(Control, Ring, &str); 5] = [
            (Control::Base, Ring::Steps(&["1", "2", "3", "4"]), names.base),
            (Control::SirenMode, Ring::Shapes, names.mode),
            (Control::Beat, Ring::Steps(&beat_steps), names.beat),
            (Control::SirenLevel, Ring::Arc, names.level),
            (Control::SirenEcho, Ring::Arc, names.echo),
        ];
        for (c, ring, name) in stepped {
            actions.extend(knob(
                ui,
                rect(x, top + 4.0, KNOB, KNOB),
                model,
                c,
                ring,
                Unit::Effects,
                1.0,
            ));
            effects_label(ui, x + KNOB / 2.0, name);
            x += KNOB + gap;
        }
        for (c, colour, name) in
            [(Control::Siren, RED, names.siren), (Control::Drum, FG, names.drum)]
        {
            let cx = x + cell / 2.0;
            actions.extend(trigger(ui, rect(cx - 21.0, top + 15.0, 42.0, 42.0), model, c, colour));
            effects_label(ui, cx, name);
            x += cell + gap;
        }

        // The tape deck row: Drive, Lo Cut and Hi Cut, then the keys, then the dial.
        let top = DECK_TOP + GROUP_PAD_TOP;
        let row = at(0.0, top + 72.0).y;
        let deck_label = |ui: &Ui, cx: f32, text: &str| {
            label(ui.painter(), at(cx, 0.0).x, row, text, theme::semibold(), ink)
        };
        // The three knobs stand a little apart, so that a long label fits under each one.
        let (left, right) = TONE_GROUP;
        let edge = 5.0;
        let gap = ((right - left) - 2.0 * GROUP_PAD - 3.0 * KNOB - 2.0 * edge) / 2.0;
        for (i, (c, name)) in [
            (Control::Drive, names.drive),
            (Control::LoCut, names.lo_cut),
            (Control::HiCut, names.hi_cut),
        ]
        .into_iter()
        .enumerate()
        {
            let x = left + GROUP_PAD + edge + (KNOB + gap) * i as f32;
            actions.extend(knob(
                ui,
                rect(x, top + 4.0, KNOB, KNOB),
                model,
                c,
                Ring::Arc,
                Unit::Effects,
                1.0,
            ));
            deck_label(ui, x + KNOB / 2.0, name);
        }
        // Each group of keys has two places.
        let place = |(left, right): (f32, f32), place: usize| {
            let gap = ((right - left) - 2.0 * GROUP_PAD - 2.0 * cell) / 3.0;
            left + GROUP_PAD + gap * (place + 1) as f32 + cell * (place as f32 + 0.5)
        };
        for (cx, c, name, press, lit) in [
            (place(TIME_GROUP, 0), Control::Double, "\u{d7}2", Press::Latch, GREEN),
            (place(TIME_GROUP, 1), Control::Sync, names.sync, Press::Latch, GREEN),
            (place(TAPE_GROUP, 0), Control::Loop, names.tape_loop, Press::TapOrHold, LOOP_LIT),
            (place(TAPE_GROUP, 1), Control::Reverse, names.reverse, Press::TapOrHold, REVERSE_LIT),
        ] {
            actions.extend(key(ui, rect(cx - 17.0, top + 19.0, 34.0, 34.0), model, c, press, lit));
            deck_label(ui, cx, name);
        }
        let (left, right) = DIAL_GROUP;
        let glass = rect(left + GROUP_PAD, DECK_TOP + 10.0, right - left - 2.0 * GROUP_PAD, 90.0);
        dial(ui, glass, model, ink);

        // The echo presets: a name, then one key for each preset, then the [i] key.
        let (left, right) = PRESET_GROUP;
        let middle = at(0.0, PRESET_TOP + PRESET_H / 2.0).y;
        ui.painter().text(
            pos2(at(left + GROUP_PAD + 4.0, 0.0).x, middle),
            egui::Align2::LEFT_CENTER,
            names.preset,
            theme::label_font(theme::semibold()),
            ink,
        );
        let first = left + GROUP_PAD + 66.0;
        let gap = 8.0;
        let info_x = right - GROUP_PAD - INFO_KEY;
        let count = PRESETS.len() as f32;
        let key_w = (info_x - gap - first - gap * (count - 1.0)) / count;
        for (i, preset) in strings.presets.iter().enumerate() {
            let x = first + (key_w + gap) * i as f32;
            let lit = model.preset == Some(i);
            let tip = TipText { name: preset.name, text: Some(preset.hint), ..TipText::default() };
            let place = rect(x, PRESET_TOP + 9.0, key_w, 32.0);
            if flat_key(ui, place, ("preset", i), preset.name, Some(tip), Some(lit)) {
                actions.push(Action::Preset(i));
            }
        }
        let tip = TipText { name: strings.tips.about, ..TipText::default() };
        let place = rect(info_x, PRESET_TOP + 9.0, INFO_KEY, 32.0);
        if flat_key(ui, place, ("info", 0), "i", Some(tip), None) {
            self.about_open = !self.about_open;
        }

        // The about dialogue lies over the tower. The controls under it do not react.
        if self.about_open {
            let outcome = about::show(ui, model.lang, &grain, &mut self.about);
            if let Some(lang) = outcome.lang {
                actions.push(Action::Language(lang));
            }
            if outcome.close {
                self.about_open = false;
                ui.ctx().request_repaint();
            }
        }
        actions
    }

    /// The rack: the two panels with their gradients and grain, and the outlines of the groups.
    /// The silver panel holds two rows, and its gradient runs over both.
    fn paint_rack(&self, ui: &Ui, origin: Pos2, grain: &TextureHandle) {
        // The rack never changes, so its triangles are made once.
        let place = (origin.x.to_bits(), origin.y.to_bits());
        paint::cached(ui, "rack", place, |painter| Self::draw_rack(painter, origin, grain));
    }

    fn draw_rack(painter: &egui::Painter, origin: Pos2, grain: &TextureHandle) {
        let at = |x: f32, y: f32| origin + vec2(pu(x), pu(y));
        let whole = Rect::from_min_max(at(0.0, 0.0), at(TOWER_W, TOWER_H));
        painter.rect_filled(whole, 0.0, fg(0.05));
        let r = pu(12.0);
        let split = at(0.0, EFFECTS_TOP - 10.0).y;

        let preamp = Rect::from_min_max(whole.min, pos2(whole.right(), split));
        paint::vertical_gradient(
            painter,
            preamp,
            [r, r, 0.0, 0.0],
            &[(0.0, fg(0.07)), (0.55, fg(0.03)), (1.0, BG)],
        );
        paint::grain(painter, grain, preamp.shrink2(vec2(0.0, r / 2.0)), 0.22);
        painter.hline(
            preamp.x_range().shrink(r),
            preamp.top() + 0.5,
            Stroke::new(1.0, white(0.14)),
        );
        painter.hline(preamp.x_range(), preamp.bottom() - 0.5, Stroke::new(1.0, theme::black(0.7)));

        let effects = Rect::from_min_max(pos2(whole.left(), split), whole.max);
        paint::vertical_gradient(
            painter,
            effects,
            [0.0, 0.0, r, r],
            &[(0.0, fg(0.84)), (0.45, fg(0.76)), (1.0, fg(0.68))],
        );
        paint::grain(painter, grain, effects.shrink2(vec2(0.0, r / 2.0)), 0.3);
        painter.hline(effects.x_range(), effects.top() + 0.5, Stroke::new(1.0, white(0.7)));
        painter.hline(
            effects.x_range().shrink(r),
            effects.bottom() - 1.0,
            Stroke::new(2.0, theme::black(0.22)),
        );

        painter.rect_stroke(whole, r, Stroke::new(1.0, fg(0.32)), egui::StrokeKind::Inside);

        for ((left, right), top, ink) in [
            (WAYS_GROUP, PREAMP_TOP, FG),
            (SHAPING_GROUP, PREAMP_TOP, FG),
            (SEND_GROUP, PREAMP_TOP, FG),
            (ECHO_GROUP, EFFECTS_TOP, BG),
            (SIREN_GROUP, EFFECTS_TOP, BG),
            (TONE_GROUP, DECK_TOP, BG),
            (TIME_GROUP, DECK_TOP, BG),
            (TAPE_GROUP, DECK_TOP, BG),
            (DIAL_GROUP, DECK_TOP, BG),
            (PRESET_GROUP, PRESET_TOP, BG),
        ] {
            let height = if top == PRESET_TOP { PRESET_H } else { GROUP_H };
            let group = Rect::from_min_max(at(left, top), at(right, top + height));
            painter.rect_stroke(
                group,
                pu(12.0),
                Stroke::new(1.0, theme::alpha(ink, 0.26)),
                egui::StrokeKind::Inside,
            );
        }
    }
}
