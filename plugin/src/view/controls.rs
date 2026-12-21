//! The controls of the tower, drawn as the CSS of the web app draws them (`reference/tower.css`)
//! and handled as its component handles them (`reference/tower.js`).
//!
//! Sizes in the comments are CSS units: SVG units of a 100-unit knob, or `--pu` layout units.
//!
//! The latching keys and the tuner dial of the tape deck row are not in the web app. They are
//! built from its rules: the keys from `.tower-erase`, the dial from `.tower-slot`, the unlit
//! `.tower-switch` and the meter ticks of a way.
//!
//! Every control has a tip, which shows while the mouse rests on it. Its text comes from
//! `crate::i18n`, in the language of the window.

use super::paint::{
    self, Stop, cached, capsule, disc_linear, disc_radial, disc_shadow, fade, knob_arc, knob_dir,
    rect_key,
};
use super::theme::{self, BG, FG, GREEN, MUTED, RED, black, fg, fg_dark, mix, pu, white};
use super::{Action, Control, Model};
use crate::i18n::{Strings, Tip};
use control_tower_core::state::{MAX_ECHO_SECONDS, NOTE_BEATS, NOTE_NAMES, echo_seconds};
use egui::{
    Align2, Color32, Painter, Pos2, Rect, Response, RichText, Sense, Stroke, Ui, pos2, vec2,
};

/// The two panels of the tower. Their ink is the colour of the marks on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// The dark top panel.
    Preamp,
    /// The silver bottom panel.
    Effects,
}

impl Unit {
    pub fn ink(self) -> Color32 {
        match self {
            Unit::Preamp => FG,
            Unit::Effects => BG,
        }
    }

    /// The faint ink of tracks and unlit marks.
    fn faint(self) -> Color32 {
        match self {
            Unit::Preamp => white(0.16),
            Unit::Effects => black(0.28),
        }
    }
}

/// What is drawn around a knob.
#[derive(Debug, Clone, Copy)]
pub enum Ring<'a> {
    /// An arc that fills with the value.
    Arc,
    /// The 27 meter ticks of a way, with how many are lit and their colour.
    Meter(usize, Color32),
    /// The 11 ticks of Sweep.
    Sweep,
    /// A label at each of four corners.
    Steps(&'a [&'a str; 4]),
    /// An icon at each of four corners: the siren shapes.
    Shapes,
}

/// How far a drag turns a knob: the web app adds `(up + right * 0.6) / 150` per pixel.
const DRAG_PIXELS: f32 = 150.0;
/// A press on Kill or Send longer than this acts only while held, as in the web app.
const HOLD_SECONDS: f64 = 0.4;

/// The four corners where the step labels sit, in SVG units, from step 0 to step 3.
const CORNERS: [(f32, f32); 4] = [(15.4, 84.6), (15.4, 15.4), (84.6, 15.4), (84.6, 84.6)];

/// The siren shapes, as polylines in their 28 by 24 SVG box (`ai` in `tower.js`).
fn shape(i: usize) -> Vec<Vec<(f32, f32)>> {
    let bezier = |p: [(f32, f32); 4]| -> Vec<(f32, f32)> {
        (0..=12)
            .map(|k| {
                let t = k as f32 / 12.0;
                let u = 1.0 - t;
                let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                (
                    w[0] * p[0].0 + w[1] * p[1].0 + w[2] * p[2].0 + w[3] * p[3].0,
                    w[0] * p[0].1 + w[1] * p[1].1 + w[2] * p[2].1 + w[3] * p[3].1,
                )
            })
            .collect()
    };
    match i {
        // Wail: three curves, up, down, up.
        0 => vec![
            [
                bezier([(2.0, 17.0), (3.0, 10.0), (6.0, 7.0), (10.0, 7.0)]),
                bezier([(10.0, 7.0), (11.0, 14.0), (14.0, 17.0), (18.0, 17.0)]),
                bezier([(18.0, 17.0), (19.0, 10.0), (22.0, 7.0), (26.0, 7.0)]),
            ]
            .concat(),
        ],
        // Pulse: two blocks.
        1 => vec![
            vec![(3.0, 17.0), (3.0, 7.0), (11.0, 7.0), (11.0, 17.0), (3.0, 17.0)],
            vec![(17.0, 17.0), (17.0, 7.0), (25.0, 7.0), (25.0, 17.0), (17.0, 17.0)],
        ],
        // Two Tone: low, high, low.
        2 => vec![vec![
            (2.0, 17.0),
            (10.0, 17.0),
            (10.0, 7.0),
            (18.0, 7.0),
            (18.0, 17.0),
            (26.0, 17.0),
        ]],
        // Fall: three falling ramps.
        _ => vec![vec![
            (2.0, 17.0),
            (2.0, 7.0),
            (10.0, 17.0),
            (10.0, 7.0),
            (18.0, 17.0),
            (18.0, 7.0),
            (26.0, 17.0),
        ]],
    }
}

/// What a tip shows: the name of the control, its value, what it does and how to move it.
#[derive(Debug, Clone, Copy, Default)]
pub struct TipText<'a> {
    pub name: &'a str,
    pub value: Option<&'a str>,
    pub text: Option<&'a str>,
    pub how: Option<&'a str>,
}

/// Draw a tip: the name in bold with the value beside it, then the text, then the faint line
/// that says how to move the control.
pub fn tip_ui(ui: &mut Ui, tip: TipText) {
    ui.set_max_width(ui.spacing().tooltip_width);
    ui.horizontal(|ui| {
        ui.label(RichText::new(tip.name).family(theme::bold()).color(FG));
        if let Some(value) = tip.value {
            ui.label(RichText::new(value).color(MUTED));
        }
    });
    if let Some(text) = tip.text {
        ui.label(RichText::new(text).color(fg(0.86)));
    }
    if let Some(how) = tip.how {
        ui.label(RichText::new(how).color(MUTED));
    }
}

/// The name and the text of the tip of a control.
fn tip_of(c: Control, s: &Strings) -> (String, &'static str) {
    let t = &s.tips;
    let way = |i: usize, tip: &Tip| (tip.name.replace("{way}", s.labels.ways[i]), tip.text);
    let plain = |tip: &Tip| (tip.name.to_owned(), tip.text);
    match c {
        Control::Sub => way(0, &t.ways),
        Control::Bass => way(1, &t.ways),
        Control::Mid => way(2, &t.ways),
        Control::High => way(3, &t.ways),
        Control::Tweet => way(4, &t.ways),
        Control::KillSub => way(0, &t.kill),
        Control::KillBass => way(1, &t.kill),
        Control::KillMid => way(2, &t.kill),
        Control::KillHigh => way(3, &t.kill),
        Control::KillTweet => way(4, &t.kill),
        Control::Growl => plain(&t.growl),
        Control::Sweep => plain(&t.sweep),
        Control::EchoSend => plain(&t.echo_send),
        Control::Send => plain(&t.send),
        Control::Repeat => plain(&t.repeat),
        Control::EchoTime => plain(&t.echo_time),
        Control::Erase => plain(&t.erase),
        Control::EchoLevel => plain(&t.echo_level),
        Control::Crash => plain(&t.crash),
        Control::Base => plain(&t.base),
        Control::SirenMode => plain(&t.mode),
        Control::Beat => plain(&t.beat),
        Control::SirenLevel => plain(&t.siren_level),
        Control::SirenEcho => plain(&t.siren_echo),
        Control::Siren => plain(&t.siren),
        Control::Drum => plain(&t.drum),
        Control::Drive => plain(&t.drive),
        Control::LoCut => plain(&t.lo_cut),
        Control::HiCut => plain(&t.hi_cut),
        Control::Double => plain(&t.double),
        Control::Sync => plain(&t.sync),
        Control::EchoNote => plain(&t.echo_note),
        Control::Loop => plain(&t.tape_loop),
        Control::Reverse => plain(&t.reverse),
    }
}

/// The value of a control as the tip shows it. The host gives the text, in English. Its two
/// kinds of words have a name in each language: the shapes of the siren, and Off.
fn value_text(model: &Model, c: Control) -> &str {
    let strings = model.lang.strings();
    match (c, model.texts[c.index()].as_str()) {
        (Control::SirenMode, _) => {
            let step = (model.values[c.index()] * 3.0).round() as usize;
            strings.modes[step.min(3)]
        }
        (_, "Off") => strings.labels.off,
        (_, text) => text,
    }
}

/// Whether a control may show its tip now. A tip is for a mouse that came to rest on a control,
/// and it must never lie over a control that is being played. So no tip shows while a mouse
/// button is down. After a press on a control, its tip stays away until the mouse has left the
/// control.
pub fn tip_allowed(ui: &Ui, response: &Response) -> bool {
    let id = response.id.with("pressed");
    let down = ui.input(|i| i.pointer.any_down());
    let over = response.contains_pointer() || response.is_pointer_button_down_on();
    let was_pressed = ui.memory(|m| m.data.get_temp::<bool>(id)).unwrap_or(false);
    let pressed = if down && over { true } else { was_pressed && over };
    if pressed != was_pressed {
        ui.memory_mut(|m| m.data.insert_temp(id, pressed));
    }
    !down && !pressed
}

/// Give a control its tip, which shows after the mouse has rested on it for a moment. The text
/// is made only while the tip shows.
fn with_tip(
    ui: &Ui,
    response: Response,
    model: &Model,
    c: Control,
    value: bool,
    how: Option<&str>,
) -> Response {
    if !tip_allowed(ui, &response) {
        return response;
    }
    response.on_hover_ui(|ui| {
        let (name, text) = tip_of(c, model.lang.strings());
        let value = value.then(|| value_text(model, c));
        tip_ui(ui, TipText { name: &name, value, text: Some(text), how });
    })
}

fn snap(value: f32, steps: u32) -> f32 {
    if steps == 0 { value } else { (value * steps as f32).round() / steps as f32 }
}

/// Draw a knob of size `rect` and handle its drag. `opacity` dims it, as a killed way.
pub fn knob(
    ui: &mut Ui,
    rect: Rect,
    model: &Model,
    c: Control,
    ring: Ring,
    unit: Unit,
    opacity: f32,
) -> Vec<Action> {
    let value = model.values[c.index()];
    let response =
        ui.interact(rect, ui.make_persistent_id(("knob", c.index())), Sense::click_and_drag());
    let response = with_tip(ui, response, model, c, true, Some(model.lang.strings().tips.turn));
    let actions = drag(ui, &response, c, value);
    let s = rect.width() / 100.0;
    let center = rect.center();
    let o = |col: Color32| fade(col, opacity);
    let place = (rect_key(rect), opacity.to_bits(), unit == Unit::Effects);

    // The ring. Each state of a meter keeps its own triangles, because a meter moves all the time.
    let step = |steps: f32| (value * steps).round() as usize;
    let (lit, ring_key) = match ring {
        Ring::Arc => (0, (0, value.to_bits(), Color32::TRANSPARENT)),
        Ring::Meter(lit, colour) => (lit, (1, 0, colour)),
        Ring::Sweep => (0, (2, step(10.0) as u32, Color32::TRANSPARENT)),
        Ring::Steps(_) => (0, (3, 0, Color32::TRANSPARENT)),
        Ring::Shapes => (0, (4, step(3.0) as u32, Color32::TRANSPARENT)),
    };
    cached(ui, ("knob-ring", c.index(), lit), (ring_key, place), |painter| match ring {
        Ring::Arc => {
            knob_arc(painter, center, 46.0 * s, 0.0, 1.0, 4.0 * s, o(unit.faint()));
            knob_arc(painter, center, 46.0 * s, 0.0, value, 4.0 * s, o(unit.ink()));
        }
        Ring::Meter(lit, colour) => {
            for i in 0..27 {
                let d = knob_dir(i as f32 / 26.0);
                let colour = if i < lit { colour } else { unit.faint() };
                capsule(painter, center + d * 48.0 * s, center + d * 41.0 * s, 3.2 * s, o(colour));
            }
        }
        Ring::Sweep => {
            for i in 0..=10 {
                let d = knob_dir(i as f32 / 10.0);
                let on = step(10.0) > 0 && i <= step(10.0);
                let colour = if on { unit.ink() } else { unit.faint() };
                painter.line_segment(
                    [center + d * 49.0 * s, center + d * 41.0 * s],
                    Stroke::new(4.0 * s, o(colour)),
                );
            }
        }
        Ring::Steps(_) => {}
        Ring::Shapes => {
            for (i, (x, y)) in CORNERS.iter().enumerate() {
                let alpha = if i == step(3.0) { 1.0 } else { 0.5 };
                let stroke = Stroke::new(2.4 * s, o(fade(unit.ink(), alpha)));
                for line in shape(i) {
                    let points: Vec<Pos2> = line
                        .iter()
                        .map(|(px, py)| {
                            rect.min + vec2((x - 11.2 + 0.8 * px) * s, (y - 9.6 + 0.8 * py) * s)
                        })
                        .collect();
                    painter.add(egui::Shape::line(points, stroke));
                }
            }
        }
    });
    if let Ring::Steps(names) = ring {
        for (i, (x, y)) in CORNERS.iter().enumerate() {
            let alpha = if i == step(3.0) { 1.0 } else { 0.5 };
            ui.painter().text(
                rect.min + vec2(x * s, y * s),
                Align2::CENTER_CENTER,
                names[i],
                egui::FontId::new(22.0 * s, theme::bold()),
                o(fade(unit.ink(), alpha)),
            );
        }
    }

    // The cap: 70% of the knob, with a darker disc inside and a pointer.
    let hovered = response.hovered();
    cached(ui, ("knob-cap", c.index()), (value.to_bits(), hovered, place), |painter| {
        let r = 35.0 * s;
        match unit {
            Unit::Preamp => {
                disc_shadow(painter, center, r, vec2(0.0, 3.0 * s), 7.0 * s, o(black(0.55)))
            }
            Unit::Effects => {
                disc_shadow(painter, center, r, vec2(0.0, 4.0 * s), 7.0 * s, o(black(0.48)));
                disc_shadow(painter, center, r, vec2(0.0, 1.0 * s), 2.0 * s, o(black(0.6)));
            }
        }
        let hover = if hovered { 1.14 } else { 1.0 };
        let lift = |p: f32| o(fg((p * hover).min(1.0)));
        disc_linear(
            painter,
            center,
            r,
            160.0,
            &[(0.0, lift(0.22)), (0.52, lift(0.13)), (1.0, lift(0.08))],
        );
        let highlight = if unit == Unit::Effects { 0.3 } else { 0.2 };
        painter.circle_stroke(center, r - 0.5, Stroke::new(1.0, o(white(0.05))));
        knob_arc(painter, center, r - 0.5, 0.36, 0.64, 1.0, o(white(highlight)));
        disc_linear(painter, center, r * 0.74, 340.0, &[(0.0, lift(0.18)), (1.0, lift(0.12))]);
        let d = knob_dir(value);
        capsule(painter, center + d * r * 0.82, center + d * r * 0.30, pu(3.0), o(FG));
    });
    actions
}

/// The drag of a knob: up or right turns it up, and a double-click resets it.
fn drag(ui: &Ui, response: &Response, c: Control, value: f32) -> Vec<Action> {
    let mut actions = Vec::new();
    let id = response.id.with("raw");
    if response.double_clicked() {
        actions.push(Action::Reset(c));
        return actions;
    }
    if response.drag_started() {
        ui.memory_mut(|m| m.data.insert_temp(id, value));
        actions.push(Action::Begin(c));
    }
    if response.dragged() {
        let delta = response.drag_delta();
        let raw = ui.memory(|m| m.data.get_temp::<f32>(id)).unwrap_or(value);
        let raw = (raw + (delta.x * 0.6 - delta.y) / DRAG_PIXELS).clamp(0.0, 1.0);
        ui.memory_mut(|m| m.data.insert_temp(id, raw));
        let next = snap(raw, c.steps());
        if next != value {
            actions.push(Action::Set(c, next));
        }
    }
    if response.drag_stopped() {
        actions.push(Action::End(c));
    }
    actions
}

/// A press that ends when the mouse lets go. It remembers its own press, so it never turns off a
/// control that the host turned on. Returns the actions and whether this press holds it.
fn hold(ui: &Ui, response: &Response, c: Control) -> (Vec<Action>, bool) {
    let id = response.id.with("held");
    let held = ui.memory(|m| m.data.get_temp::<bool>(id)).unwrap_or(false);
    let down = response.is_pointer_button_down_on();
    if down && !held {
        ui.memory_mut(|m| m.data.insert_temp(id, true));
        (vec![Action::Begin(c), Action::Set(c, 1.0)], true)
    } else if !down && held {
        ui.memory_mut(|m| m.data.insert_temp(id, false));
        (vec![Action::Set(c, 0.0), Action::End(c)], false)
    } else {
        (Vec::new(), held)
    }
}

/// One change as one gesture.
fn set_once(c: Control, v: f32) -> Vec<Action> {
    vec![Action::Begin(c), Action::Set(c, v), Action::End(c)]
}

/// The press of a switch or of a latching key. A tap turns it on or off. With `hold`, a press
/// longer than 400 ms turns it back on release, so it acts only while held.
fn toggle(ui: &Ui, response: &Response, c: Control, on: bool, hold: bool) -> Vec<Action> {
    let id = response.id.with("press");
    let press = ui.memory(|m| m.data.get_temp::<(f64, bool)>(id));
    let down = response.is_pointer_button_down_on();
    let now = ui.input(|i| i.time);
    let mut actions = Vec::new();
    match press {
        None if down => {
            ui.memory_mut(|m| m.data.insert_temp(id, (now, on)));
            actions = set_once(c, if on { 0.0 } else { 1.0 });
        }
        Some((at, was)) if !down => {
            ui.memory_mut(|m| m.data.remove::<(f64, bool)>(id));
            if hold && now - at > HOLD_SECONDS {
                actions = set_once(c, if was { 1.0 } else { 0.0 });
            }
        }
        _ => {}
    }
    if down {
        ui.ctx().request_repaint();
    }
    actions
}

/// Whether a control shows as on, once `actions` apply.
fn shown_after(actions: &[Action], on: bool) -> bool {
    actions
        .iter()
        .rev()
        .find_map(|a| if let Action::Set(_, v) = a { Some(*v > 0.5) } else { None })
        .unwrap_or(on)
}

/// How a key answers a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// It is on while held: Erase.
    Hold,
    /// A tap turns it on or off: x2 and Sync.
    Latch,
    /// A tap turns it on or off, and a long press acts only while held: Loop and Reverse.
    TapOrHold,
}

/// A Kill or Send switch: a pill with a cap that slides. A tap toggles it. A press longer than
/// 400 ms toggles it back on release, so it acts only while held.
pub fn switch(
    ui: &mut Ui,
    rect: Rect,
    model: &Model,
    c: Control,
    lit: Color32,
    send: bool,
) -> Vec<Action> {
    let on = model.values[c.index()] > 0.5;
    let response = ui.interact(
        rect.expand(pu(6.0)),
        ui.make_persistent_id(("switch", c.index())),
        Sense::click_and_drag(),
    );
    let response = with_tip(ui, response, model, c, false, None);
    let actions = toggle(ui, &response, c, on, true);
    let shown = shown_after(&actions, on);

    let hovered = response.hovered();
    cached(ui, ("switch", c.index()), (shown, hovered, lit, send, rect_key(rect)), |painter| {
        let radius = rect.width() / 2.0;
        if shown {
            let glow = theme::alpha(lit, 0.4);
            paint::rect_shadow(painter, rect, radius, vec2(0.0, 0.0), pu(16.0), glow);
            painter.rect_filled(rect, radius, lit);
        } else {
            painter.rect_filled(rect, radius, black(0.5));
            // The inner shadow at the top of the slot.
            paint::vertical_gradient(
                painter,
                Rect::from_min_size(rect.min, vec2(rect.width(), pu(10.0))),
                [radius, radius, 0.0, 0.0],
                &[(0.0, black(0.45)), (1.0, black(0.0))],
            );
        }
        let border = if hovered { white(0.4) } else { white(0.12) };
        painter.rect_stroke(rect, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);

        // The cap sits at the top, and moves down for a killed way or a Send that is off.
        let down_pos = if send { !shown } else { shown };
        let cap_h = pu(30.0);
        let top = if down_pos { rect.bottom() - cap_h - 3.0 } else { rect.top() + 3.0 };
        let cap =
            Rect::from_min_size(pos2(rect.left() + 3.0, top), vec2(rect.width() - 6.0, cap_h));
        let cap_r = cap.width() / 2.0;
        paint::rect_shadow(painter, cap, cap_r, vec2(0.0, 2.0), 4.0, black(0.55));
        paint::vertical_gradient(
            painter,
            cap,
            [cap_r; 4],
            &[(0.0, Color32::WHITE), (1.0, fg_dark(0.85))],
        );
        paint::vertical_gradient(
            painter,
            Rect::from_min_max(pos2(cap.left(), cap.bottom() - 4.0), cap.max),
            [0.0, 0.0, cap_r, cap_r],
            &[(0.0, black(0.0)), (1.0, black(0.12))],
        );
    });
    actions
}

/// A square black key with a grey button, which lights in `lit` while it is on. Erase is the key
/// of the web app. The latching keys of the tape deck row take its shape.
pub fn key(
    ui: &mut Ui,
    rect: Rect,
    model: &Model,
    c: Control,
    press: Press,
    lit: Color32,
) -> Vec<Action> {
    let response = ui.interact(
        rect.expand(pu(9.0)),
        ui.make_persistent_id(("key", c.index())),
        Sense::click_and_drag(),
    );
    let response = with_tip(ui, response, model, c, false, None);
    let value = model.values[c.index()] > 0.5;
    let (actions, on) = match press {
        Press::Hold => {
            let (actions, held) = hold(ui, &response, c);
            if held {
                ui.ctx().request_repaint();
            }
            (actions, held || value)
        }
        Press::Latch | Press::TapOrHold => {
            let actions = toggle(ui, &response, c, value, press == Press::TapOrHold);
            let on = shown_after(&actions, value);
            (actions, on)
        }
    };
    let hovered = response.hovered();
    cached(ui, ("key", c.index()), (on, hovered, lit, rect_key(rect)), |painter| {
        paint::rect_shadow(painter, rect, 4.0, vec2(0.0, 2.0), 4.0, black(0.4));
        painter.rect_filled(rect.translate(vec2(0.0, 1.0)), 4.0, white(0.55));
        painter.rect_filled(rect, 4.0, BG);
        let inner = rect.shrink(pu(5.0));
        if on {
            let inner = inner.shrink(inner.width() * 0.05);
            paint::rect_shadow(painter, inner, 2.0, vec2(0.0, 0.0), 10.0, theme::alpha(lit, 0.9));
            painter.rect_filled(inner, 2.0, lit);
        } else {
            button_face(painter, inner, if hovered { 1.06 } else { 1.0 });
        }
    });
    actions
}

/// The grey face of a button that is not lit: a gradient, a light line at the top and a shade at
/// the bottom, as `.tower-erase i`. `light` makes it brighter under the mouse or darker when down.
fn button_face(painter: &Painter, face: Rect, light: f32) {
    paint::vertical_gradient(
        painter,
        face,
        [2.0; 4],
        &[
            (0.0, fg_dark((0.92 * light).min(1.0))),
            (0.35, fg_dark((0.88 * light).min(1.0))),
            (1.0, fg_dark(0.68 * light)),
        ],
    );
    painter.line_segment(
        [face.left_top() + vec2(2.0, 0.5), face.right_top() + vec2(-2.0, 0.5)],
        Stroke::new(1.0, white(0.45)),
    );
    paint::vertical_gradient(
        painter,
        Rect::from_min_max(pos2(face.left(), face.bottom() - 3.0), face.max),
        [0.0, 0.0, 2.0, 2.0],
        &[(0.0, black(0.0)), (1.0, black(0.28))],
    );
}

/// A round trigger with a chrome bezel and a coloured button: Crash, Siren and Drum.
pub fn trigger(ui: &mut Ui, rect: Rect, model: &Model, c: Control, colour: Color32) -> Vec<Action> {
    let response = ui.interact(
        rect.expand(pu(9.0)),
        ui.make_persistent_id(("trigger", c.index())),
        Sense::click_and_drag(),
    );
    let response = with_tip(ui, response, model, c, false, None);
    // Crash fires on press and lets go on release, so a host records one hit.
    let (actions, held) = hold(ui, &response, c);
    let on = held || model.values[c.index()] > 0.5;
    let hovered = response.hovered();
    cached(ui, ("trigger", c.index()), (on, hovered, colour, rect_key(rect)), |painter| {
        let center = rect.center();
        let r = rect.width() / 2.0;
        let s = rect.width() / 42.0;

        disc_shadow(painter, center, r, vec2(0.0, 3.0 * s), 5.0 * s, black(0.5));
        painter.circle_filled(center, r + 1.0, black(0.55));
        let chrome: [Stop; 7] = [
            (0.0, fg_dark(0.92)),
            (0.14, fg_dark(0.48)),
            (0.30, fg_dark(0.88)),
            (0.50, fg_dark(0.42)),
            (0.66, fg_dark(0.90)),
            (0.84, fg_dark(0.46)),
            (1.0, fg_dark(0.92)),
        ];
        paint::conic_ring(painter, center, r * 0.806, r, 15.0, &chrome);
        painter.circle_filled(center, r * 0.806, Color32::BLACK);

        // The button: 56% of the trigger, raised above a darker side that it sinks into when on.
        let br = r * 0.56;
        let hover = if hovered { 1.1 } else { 1.0 };
        let tint = |c: Color32| {
            let [r0, g0, b0, _] = c.to_array();
            let f = |v: u8| ((v as f32 * hover).min(255.0)) as u8;
            Color32::from_rgb(f(r0), f(g0), f(b0))
        };
        if on {
            let bc = center + vec2(0.0, 0.02 * 2.0 * br);
            let glow = theme::alpha(colour, 0.75);
            disc_shadow(painter, bc, br + 2.0 * s, vec2(0.0, 0.0), 14.0 * s, glow);
            disc_radial(
                painter,
                bc,
                br,
                bc,
                &[(0.0, mix(colour, 0.35, Color32::WHITE)), (0.7, colour), (1.0, colour)],
            );
        } else {
            let bc = center - vec2(0.0, 0.07 * 2.0 * br);
            let under = bc + vec2(0.0, 5.0 * s);
            disc_shadow(painter, under, br, vec2(0.0, 0.0), 4.0 * s, Color32::BLACK);
            painter.circle_filled(bc + vec2(0.0, 3.0 * s), br, mix(colour, 0.42, Color32::BLACK));
            let focus = bc + vec2((0.40 - 0.5) * 2.0 * br, (0.28 - 0.5) * 2.0 * br);
            disc_radial(
                painter,
                bc,
                br,
                focus,
                &[
                    (0.0, tint(mix(colour, 0.72, Color32::WHITE))),
                    (0.45, tint(colour)),
                    (1.0, tint(mix(colour, 0.62, Color32::BLACK))),
                ],
            );
        }
    });
    if held {
        ui.ctx().request_repaint();
    }
    actions
}

/// The Echo Time fader: a long slot with a scale and a ridged cap, and its labels below.
///
/// With Sync on, the fader serves the note and not the time, so `c` can change between frames. A
/// drag stays on the control it began on, so that its gesture ends on that control.
pub fn fader(
    ui: &mut Ui,
    track: Rect,
    model: &Model,
    c: Control,
    labels: [&str; 3],
    ink: Color32,
) -> Vec<Action> {
    let value = model.values[c.index()];
    let cap_w = pu(24.0);
    let cap_h = pu(46.0);
    let span = track.width() - cap_w;
    let cap_x = |v: f32| track.left() + v * span;
    let response = ui.interact(track, ui.make_persistent_id("fader"), Sense::click_and_drag());
    let response = with_tip(ui, response, model, c, true, Some(model.lang.strings().tips.slide));
    let id = response.id.with("offset");
    let bound = response.id.with("control");
    let mut actions = Vec::new();
    let at = |x: f32| (x - track.left() - cap_w / 2.0) / span;
    if response.double_clicked() {
        actions.push(Action::Reset(c));
    } else if response.drag_started() {
        let x = response.interact_pointer_pos().map_or(cap_x(value), |p| p.x);
        let on_cap = (x - (cap_x(value) + cap_w / 2.0)).abs() <= cap_w / 2.0 + 8.0;
        let offset = if on_cap { value - at(x) } else { 0.0 };
        ui.memory_mut(|m| {
            m.data.insert_temp(id, offset);
            m.data.insert_temp(bound, c);
        });
        actions.push(Action::Begin(c));
        if !on_cap {
            actions.push(Action::Set(c, snap(at(x).clamp(0.0, 1.0), c.steps())));
        }
    } else if response.dragged()
        && let Some(p) = response.interact_pointer_pos()
    {
        let dragged = ui.memory(|m| m.data.get_temp::<Control>(bound)).unwrap_or(c);
        let offset = ui.memory(|m| m.data.get_temp::<f32>(id)).unwrap_or(0.0);
        let next = snap((at(p.x) + offset).clamp(0.0, 1.0), dragged.steps());
        if next != model.values[dragged.index()] {
            actions.push(Action::Set(dragged, next));
        }
    }
    if response.drag_stopped() {
        let dragged = ui.memory(|m| m.data.get_temp::<Control>(bound)).unwrap_or(c);
        ui.memory_mut(|m| m.data.remove::<Control>(bound));
        actions.push(Action::End(dragged));
    }

    let inner = track.shrink2(vec2(cap_w / 2.0, 0.0));
    cached(ui, "fader-track", (ink, rect_key(track)), |painter| {
        // The scale: 11 marks over the middle half of the track.
        for i in 0..=10 {
            let x = inner.left() + inner.width() * i as f32 / 10.0;
            let y0 = track.top() + track.height() * 0.24;
            let y1 = track.bottom() - track.height() * 0.24;
            let mark = Stroke::new(1.5, theme::alpha(ink, 0.6));
            painter.line_segment([pos2(x, y0), pos2(x, y1)], mark);
        }
        // The slot.
        let slot = Rect::from_center_size(
            pos2(inner.center().x, track.center().y),
            vec2(inner.width(), 6.0),
        );
        painter.rect_filled(slot.translate(vec2(0.0, 2.0)), 3.0, white(0.55));
        painter.rect_filled(slot.expand(1.0), 4.0, theme::alpha(ink, 0.45));
        painter.rect_filled(slot, 3.0, Color32::BLACK);
    });
    // The cap.
    let shown = actions
        .iter()
        .rev()
        .find_map(|a| match a {
            Action::Set(set, v) if *set == c => Some(*v),
            _ => None,
        })
        .unwrap_or(value);
    cached(ui, "fader-cap", (shown.to_bits(), rect_key(track)), |painter| {
        let cap = Rect::from_min_size(
            pos2(cap_x(shown), track.center().y - cap_h / 2.0),
            vec2(cap_w, cap_h),
        );
        paint::rect_shadow(painter, cap, 4.0, vec2(0.0, 5.0), 8.0, black(0.5));
        paint::rect_shadow(painter, cap, 4.0, vec2(0.0, 1.0), 2.0, Color32::BLACK);
        paint::horizontal_gradient(
            painter,
            cap,
            4.0,
            &[
                (0.0, fg(0.34)),
                (0.16, fg(0.20)),
                (0.46, fg(0.07)),
                (0.54, fg(0.13)),
                (0.84, fg(0.24)),
                (1.0, BG),
            ],
        );
        painter.line_segment(
            [cap.left_top() + vec2(3.0, 0.5), cap.right_top() + vec2(-3.0, 0.5)],
            Stroke::new(1.0, white(0.35)),
        );
        painter.rect_filled(
            Rect::from_center_size(cap.center(), vec2(3.0, cap_h)),
            0.0,
            Color32::WHITE,
        );
    });

    let painter = ui.painter();
    // The labels: Fast, the time, Slow.
    let y = track.bottom() + pu(11.0);
    let font = theme::label_font(theme::semibold());
    painter.text(
        pos2(inner.left() - cap_w / 2.0 + pu(8.0), y),
        Align2::LEFT_CENTER,
        labels[0],
        font.clone(),
        ink,
    );
    painter.text(pos2(track.center().x, y), Align2::CENTER_CENTER, labels[1], font.clone(), ink);
    painter.text(
        pos2(inner.right() + cap_w / 2.0 - pu(8.0), y),
        Align2::RIGHT_CENTER,
        labels[2],
        font,
        ink,
    );
    actions
}

/// A flat silver key with a thin outline, like a station key of a receiver. Its face is the
/// button of Erase. The echo presets, the [i] key and the keys of the about dialogue are such
/// keys. Returns whether it was pressed.
///
/// With `lamp`, a small lamp sits at the left of the key. It is dark, and lights in green while
/// the lamp is on: for a preset, while the echo is set as the preset.
pub fn flat_key(
    ui: &mut Ui,
    rect: Rect,
    slot: (&'static str, usize),
    name: &str,
    tip: Option<TipText>,
    lamp: Option<bool>,
) -> bool {
    let mut response = ui.interact(rect, ui.make_persistent_id(slot), Sense::click());
    if let Some(tip) = tip
        && tip_allowed(ui, &response)
    {
        response = response.on_hover_ui(|ui| tip_ui(ui, tip));
    }
    let (hovered, down) = (response.hovered(), response.is_pointer_button_down_on());
    cached(ui, ("flat-key", slot), (lamp, hovered, down, rect_key(rect)), |painter| {
        // The outline and the light line under it, as `.tower-slot`. A key that is down has no
        // shadow and sits one pixel lower.
        let face = if down { rect.translate(vec2(0.0, 1.0)) } else { rect };
        if !down {
            paint::rect_shadow(painter, rect, 3.0, vec2(0.0, 2.0), 4.0, black(0.3));
        }
        painter.rect_filled(face.expand(1.0), 3.0, theme::alpha(BG, 0.45));
        button_face(
            painter,
            face,
            if down {
                0.92
            } else if hovered {
                1.06
            } else {
                1.0
            },
        );
        let Some(lit) = lamp else { return };
        let lamp = Rect::from_center_size(
            pos2(face.left() + pu(13.0), face.center().y),
            vec2(pu(10.0), pu(4.0)),
        );
        if lit {
            let glow = theme::alpha(GREEN, 0.9);
            paint::rect_shadow(painter, lamp, lamp.height() / 2.0, vec2(0.0, 0.0), pu(8.0), glow);
            painter.rect_filled(lamp, lamp.height() / 2.0, GREEN);
        } else {
            painter.rect_filled(lamp.translate(vec2(0.0, 1.0)), lamp.height() / 2.0, white(0.55));
            painter.rect_filled(lamp, lamp.height() / 2.0, black(0.45));
        }
    });
    let lower = if down { 1.0 } else { 0.0 };
    // The name moves a little to the right, to leave room for the lamp.
    let aside = if lamp.is_some() { pu(4.0) } else { 0.0 };
    ui.painter().text(
        rect.center() + vec2(aside, lower),
        Align2::CENTER_CENTER,
        name,
        theme::label_font(theme::semibold()),
        BG,
    );
    response.clicked()
}

/// The shortest time on the dial, in seconds. The longest is `MAX_ECHO_SECONDS`.
const DIAL_FROM: f32 = 0.04;
/// The marks of the dial that carry a number, in seconds.
const DIAL_NUMBERS: [(f32, &str); 7] = [
    (0.05, "50"),
    (0.1, "100"),
    (0.2, "200"),
    (0.5, "500"),
    (1.0, "1 s"),
    (2.0, "2 s"),
    (4.0, "4 s"),
];
/// The small marks of the dial, in seconds.
const DIAL_MARKS: [f32; 13] =
    [0.04, 0.06, 0.07, 0.08, 0.09, 0.3, 0.4, 0.6, 0.7, 0.8, 0.9, 1.5, 3.0];
/// The notes with a name on the dial. The triplets and dotted notes between them get a mark.
const DIAL_NOTES: [usize; 5] = [0, 2, 5, 8, 10];

/// An echo time as the dial reads it: "843 ms" below one second, "1.89 s" from one second.
fn time_text(seconds: f32) -> String {
    if seconds < 0.9995 { format!("{:.0} ms", seconds * 1000.0) } else { format!("{seconds:.2} s") }
}

/// The tuner dial of the echo: a long black glass, as on a receiver. A red pointer stands at the
/// real echo time, on a scale from 40 ms to 4 s, and the readout at the top left gives its value.
/// The notes are marked where the host tempo and x2 put them, so the chosen note sits under the
/// pointer. A row of ticks shows the echo level.
///
/// Free time and Sync are the two bands of the tuner, each with its own scale. The band in use
/// is lit, and the other one is dark grey. On the lit scale, a rail and two end stops show the
/// reach of the fader, and the marks past the reach are dark grey too. A note longer than the
/// dial pins the pointer at the end: its end stop turns red, because the echo is cut there.
///
/// Nothing on the dial appears or goes away. A tape mark stays at the length of the loop while
/// Loop is on, and the pointer shows how long one pass lasts. While Loop is off, the mark hides
/// under the pointer.
pub fn dial(ui: &Ui, rect: Rect, model: &Model, ink: Color32) {
    let strings = model.lang.strings();
    let glass = ui.interact(rect, ui.make_persistent_id("dial"), Sense::hover());
    if tip_allowed(ui, &glass) {
        glass.on_hover_ui(|ui| {
            let value = match model.loop_seconds {
                Some(tape) => format!(
                    "{} {}, {} {}",
                    strings.labels.tape_loop,
                    time_text(model.echo_seconds),
                    strings.tips.tape,
                    time_text(tape)
                ),
                None => time_text(model.echo_seconds),
            };
            let tip = &strings.tips.dial;
            let (value, text) = (Some(value.as_str()), Some(tip.text));
            tip_ui(ui, TipText { name: tip.name, value, text, how: None });
        });
    }
    let place = rect_key(rect);
    let left = rect.left() + pu(72.0);
    let right = rect.right() - pu(24.0);
    let y = |units: f32| rect.top() + pu(units);
    let max = MAX_ECHO_SECONDS as f32;
    let octaves = (max / DIAL_FROM).log2();
    let x_of = |seconds: f32| {
        left + ((seconds / DIAL_FROM).log2() / octaves).clamp(0.0, 1.0) * (right - left)
    };
    let font = egui::FontId::new(pu(12.0), theme::medium());
    let dim = fade(FG, 0.5);
    // The band in use is bright: its readout or tempo, its names, its long marks and its rail.
    // The other band is dark grey. Both bands use the same inks, so they look the same when lit.
    let unlit = fade(FG, 0.22);
    let sync = model.values[Control::Sync.index()] > 0.5;
    let double = model.values[Control::Double.index()] > 0.5;
    let stretch = if double { 2.0 } else { 1.0 };
    let chosen = (model.values[Control::EchoNote.index()] * 10.0).round() as usize;
    let seconds_of = |i: usize| stretch * (NOTE_BEATS[i] * 60.0) as f32 / model.tempo.max(20.0);

    // The reach of the fader in the band in use, inside the dial. A note past an end pins the
    // pointer there. Past the long end the echo is cut, so that end stop is red.
    let (from, to) = if sync {
        (seconds_of(0), seconds_of(NOTE_BEATS.len() - 1))
    } else {
        (stretch * echo_seconds(0.0) as f32, stretch * echo_seconds(1.0) as f32)
    };
    let (from, to) = (from.clamp(DIAL_FROM, max), to.clamp(DIAL_FROM, max));
    let reached = |seconds: f32| (from * 0.999..=to * 1.001).contains(&seconds);
    let wanted = seconds_of(chosen);
    let cut = sync && wanted > max;

    // The glass and the scale of the echo time.
    let reach_key = (from.to_bits(), to.to_bits());
    cached(ui, "dial-glass", (ink, sync, reach_key, place), |painter| {
        // The recess of `.tower-slot`, the face of the preamp, and the inner shadow of a switch.
        painter.rect_filled(rect.translate(vec2(0.0, 2.0)), 4.0, white(0.55));
        painter.rect_filled(rect.expand(1.0), 5.0, theme::alpha(ink, 0.45));
        paint::vertical_gradient(
            painter,
            rect,
            [4.0; 4],
            &[(0.0, fg(0.07)), (0.55, fg(0.03)), (1.0, BG)],
        );
        paint::vertical_gradient(
            painter,
            Rect::from_min_size(rect.min, vec2(rect.width(), pu(10.0))),
            [4.0, 4.0, 0.0, 0.0],
            &[(0.0, black(0.45)), (1.0, black(0.0))],
        );
        painter.rect_stroke(rect, 4.0, Stroke::new(1.0, white(0.12)), egui::StrokeKind::Inside);
        for seconds in DIAL_MARKS {
            let x = x_of(seconds);
            let colour = if !sync && reached(seconds) { dim } else { unlit };
            painter.line_segment([pos2(x, y(30.0)), pos2(x, y(36.0))], Stroke::new(1.5, colour));
        }
        for (seconds, _) in DIAL_NUMBERS {
            let x = x_of(seconds);
            let colour = if !sync && reached(seconds) { FG } else { unlit };
            painter.line_segment([pos2(x, y(25.0)), pos2(x, y(36.0))], Stroke::new(1.5, colour));
        }
    });

    // The rails: the base line of each scale, lit across the reach of the band in use, with an
    // end stop just past each end, where the pointer rests at the end of its travel.
    cached(ui, "dial-rail", (sync, reach_key, cut, place), |painter| {
        let (ms_rail, note_rail) = (y(36.0), y(40.0));
        for rail in [ms_rail, note_rail] {
            painter.line_segment([pos2(left, rail), pos2(right, rail)], Stroke::new(1.0, unlit));
        }
        let rail = if sync { note_rail } else { ms_rail };
        let (a, b) = (x_of(from), x_of(to));
        painter.line_segment([pos2(a, rail), pos2(b, rail)], Stroke::new(1.5, FG));
        let stop = pu(3.0);
        for (x, colour) in [(a - stop, FG), (b + stop, if cut { RED } else { FG })] {
            let bar = Rect::from_center_size(pos2(x, rail), vec2(2.0, pu(7.0)));
            painter.rect_filled(bar, 1.0, colour);
        }
    });

    // The readout: the real echo time, lit with the free band. Red while a note is cut.
    let painter = ui.painter();
    let legend = |row: f32, text: &str, colour: Color32| {
        painter.text(
            pos2(rect.left() + pu(14.0), y(row)),
            Align2::LEFT_CENTER,
            text,
            font.clone(),
            colour,
        );
    };
    let readout = if cut {
        RED
    } else if sync {
        unlit
    } else {
        FG
    };
    legend(15.0, &time_text(model.echo_seconds), readout);
    for (seconds, text) in DIAL_NUMBERS {
        let at = pos2(x_of(seconds), y(15.0));
        let colour = if !sync && reached(seconds) { FG } else { unlit };
        painter.text(at, Align2::CENTER_CENTER, text, font.clone(), colour);
    }

    // The notes, where the tempo and x2 put them: dark while Sync is off, bright while it is on.
    // A chosen note past an end of the dial stands at that end, with its name.
    let note_ink = if sync { FG } else { unlit };
    let on_dial = |i: usize| (DIAL_FROM..=max).contains(&seconds_of(i));
    let pinned = sync && !on_dial(chosen);
    let colour_of = |i: usize| if sync && i == chosen { GREEN } else { note_ink };
    let key = (model.tempo.to_bits(), sync, chosen, double, place);
    cached(ui, "dial-notes", key, |painter| {
        for i in (0..NOTE_BEATS.len()).filter(|&i| on_dial(i) || (pinned && i == chosen)) {
            let x = x_of(seconds_of(i));
            let long = DIAL_NOTES.contains(&i) || (sync && i == chosen);
            let bottom = if long { 47.0 } else { 44.0 };
            let mark = Stroke::new(1.5, colour_of(i));
            painter.line_segment([pos2(x, y(40.0)), pos2(x, y(bottom))], mark);
        }
    });
    legend(57.0, &format!("{:.0} BPM", model.tempo), note_ink);
    let named = |i: usize| (on_dial(i) && DIAL_NOTES.contains(&i)) || (pinned && i == chosen);
    for i in (0..NOTE_BEATS.len()).filter(|&i| named(i)) {
        // A name near the start stays clear of the tempo.
        let at = pos2(x_of(seconds_of(i)).max(left + pu(11.0)), y(57.0));
        painter.text(at, Align2::CENTER_CENTER, NOTE_NAMES[i], font.clone(), colour_of(i));
    }

    // The echo level: the meter ticks of a way, laid in a line. The last four are red. Each
    // level keeps its own triangles, because the meter moves all the time.
    legend(76.0, strings.labels.echo, dim);
    let lit = (model.echo_meter.clamp(0.0, 1.0) * 27.0).round() as usize;
    cached(ui, ("dial-meter", lit), place, |painter| {
        let step = (right - left) / 27.0;
        let thick = pu(4.0);
        for i in 0..27 {
            let from = left + step * i as f32;
            let tick = Rect::from_min_max(
                pos2(from, y(76.0) - thick / 2.0),
                pos2(from + step - pu(5.0), y(76.0) + thick / 2.0),
            );
            let colour = match i {
                _ if i >= lit => white(0.16),
                23.. => RED,
                _ => FG,
            };
            painter.rect_filled(tick, thick / 2.0, colour);
        }
    });

    // The tape mark: a faint copy of the pointer at the length of the loop. While Loop is off,
    // it is unlit and lies under the pointer.
    let tape = model.loop_seconds.unwrap_or(model.echo_seconds);
    let (x, lit) = (x_of(tape), model.loop_seconds.is_some());
    cached(ui, "dial-tape", (x.to_bits(), lit, place), |painter| {
        let mark = Rect::from_min_max(pos2(x - 1.0, y(24.0)), pos2(x + 1.0, y(36.0)));
        painter.rect_filled(mark, 1.0, if lit { theme::alpha(RED, 0.45) } else { white(0.16) });
    });

    // The pointer, lit as a switch is. It stops above the names of the notes.
    let x = x_of(model.echo_seconds);
    cached(ui, "dial-pointer", (x.to_bits(), place), |painter| {
        let pointer = Rect::from_min_max(pos2(x - 1.0, y(24.0)), pos2(x + 1.0, y(49.0)));
        paint::rect_shadow(painter, pointer, 1.0, vec2(0.0, 0.0), pu(10.0), theme::alpha(RED, 0.4));
        painter.rect_filled(pointer, 1.0, RED);
    });
}

/// A label centred at `x`, in the middle of a row that starts at `top`.
pub fn label(
    painter: &Painter,
    x: f32,
    top: f32,
    text: &str,
    family: egui::FontFamily,
    colour: Color32,
) {
    painter.text(
        pos2(x, top + pu(14.0)),
        Align2::CENTER_CENTER,
        text,
        theme::label_font(family),
        colour,
    );
}
