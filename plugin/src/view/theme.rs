//! The look of the web app, from its dark theme (`reference/tower.css`): colours, fonts and the
//! layout unit.
//!
//! The CSS mixes its colours with `color-mix()`. The theme's foreground is #f4f4f4 and its
//! background #060606, so a mix of the two is a grey. [`fg`] gives that grey.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

/// The layout unit. The CSS sizes everything in `--pu`, which is 1 px when the tower is 1290 px
/// wide. The plugin window is 1290 units wide.
pub const PU: f32 = 0.9;

/// A length in layout units, in points.
pub fn pu(v: f32) -> f32 {
    v * PU
}

const FOREGROUND: f32 = 244.0;
const BACKGROUND: f32 = 6.0;

/// `color-mix(in srgb, var(--foreground) p%, var(--background))`.
pub fn fg(p: f32) -> Color32 {
    let v = (FOREGROUND * p + BACKGROUND * (1.0 - p)).round() as u8;
    Color32::from_gray(v)
}

/// `color-mix(in srgb, var(--foreground) p%, black)`.
pub fn fg_dark(p: f32) -> Color32 {
    Color32::from_gray((FOREGROUND * p).round() as u8)
}

/// White or black at an alpha.
pub fn white(a: f32) -> Color32 {
    Color32::from_white_alpha((a * 255.0).round() as u8)
}

pub fn black(a: f32) -> Color32 {
    Color32::from_black_alpha((a * 255.0).round() as u8)
}

/// A colour at an alpha.
pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255.0).round() as u8)
}

/// Mix two colours: `a` at `p`, `b` at the rest.
pub fn mix(a: Color32, p: f32, b: Color32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 * p + y as f32 * (1.0 - p)).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

pub const FG: Color32 = Color32::from_gray(244);
pub const BG: Color32 = Color32::from_gray(6);
pub const MUTED: Color32 = Color32::from_gray(153);
pub const RED: Color32 = Color32::from_rgb(255, 61, 46);
pub const GREEN: Color32 = Color32::from_rgb(141, 202, 60);

/// The colour of each way, Sub to Tweet.
pub const WAYS: [Color32; 5] = [
    Color32::from_rgb(255, 64, 50),
    Color32::from_rgb(255, 140, 26),
    Color32::from_rgb(255, 212, 38),
    Color32::from_rgb(168, 222, 53),
    Color32::from_rgb(47, 184, 101),
];

pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}

pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// The labels: 14 units, as `.tower-label`.
pub fn label_font(family: FontFamily) -> FontId {
    FontId::new(pu(14.0), family)
}

/// Install the Archivo fonts of the web app. Call it once per egui context.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, bytes) in [
        ("medium", &include_bytes!("../../assets/fonts/Archivo-Medium.ttf")[..]),
        ("semibold", &include_bytes!("../../assets/fonts/Archivo-SemiBold.ttf")[..]),
        ("bold", &include_bytes!("../../assets/fonts/Archivo-Bold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        let family = [vec![name.to_owned()], fallback.clone()].concat();
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    let body = [vec!["medium".to_owned()], fallback].concat();
    fonts.families.insert(FontFamily::Proportional, body);
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|style| {
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = fg(0.05);
        // A tip shows after the mouse has rested on a control for a full second, each time. The
        // window is played like an instrument, so a tip must not show in the way of a hand that
        // moves from one control to the next.
        style.interaction.tooltip_delay = 1.0;
        style.interaction.tooltip_grace_time = 0.0;
        // The tips: a dark card with the outline of the rack, and a line of about 45 letters.
        style.visuals.window_fill = fg(0.09);
        style.visuals.window_stroke = egui::Stroke::new(1.0, fg(0.32));
        style.spacing.tooltip_width = pu(330.0);
        style.spacing.item_spacing.y = pu(5.0);
        style.text_styles.insert(egui::TextStyle::Body, FontId::new(pu(14.0), medium()));
    });
}
