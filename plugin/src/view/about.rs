//! The about dialogue, which the [i] key of the preset strip opens. It says what the plugin is,
//! presents https://talawa.fm, links to the source code, and holds the language key.
//!
//! The language key shows the language of the window. A press opens a list of every language
//! above the key. The list grows in columns, so it has room for many languages.
//!
//! It is the only part of the window that appears and goes away. It lies on a layer above the
//! tower, over a dark scrim, so the controls under it do not react. Escape, the Close key or a
//! click on the scrim closes it.
//!
//! The web app has no such dialogue. Its panel is the dark panel of the preamp, and its keys are
//! the flat keys of the preset strip. It uses only colours of `theme.rs`.

use super::controls::{TipText, flat_key};
use super::paint::{self, cached, rect_key};
use super::theme::{self, BG, FG, GREEN, MUTED, black, fg, pu, white};
use super::{TOWER_H, TOWER_W};
use crate::i18n::Lang;
use egui::{
    Align2, Color32, ColorImage, FontId, Id, Order, Pos2, Rect, Sense, Stroke, TextureHandle,
    TextureOptions, Ui, pos2, vec2,
};

/// The web site that the plugin presents.
const TALAWA_URL: &str = "https://talawa.fm";
/// The source code. `Cargo.toml` holds the address of the repo.
const SOURCE_URL: &str = env!("CARGO_PKG_REPOSITORY");

/// The logo of Talawa.fm, as on the header of the web site.
const LOGO_SVG: &[u8] = include_bytes!("../../assets/logo/talawa.svg");

/// The size of the panel, in layout units, and the padding inside it.
const PANEL_W: f32 = 620.0;
const PANEL_H: f32 = 390.0;
const PAD: f32 = 30.0;
/// The side of the logo and the height of a key, in layout units.
const LOGO: f32 = 64.0;
const KEY_H: f32 = 32.0;
/// The language list: the height of a row, the width of a column, the rows in a column, and the
/// padding inside the list.
const ROW_H: f32 = 26.0;
const COLUMN_W: f32 = 140.0;
const ROWS: usize = 8;
const LIST_PAD: f32 = 6.0;

/// The logo as a texture, and the number of pixels it was made for.
pub struct Logo {
    pixels: u32,
    texture: TextureHandle,
}

/// What the dialogue keeps between frames.
#[derive(Default)]
pub struct About {
    /// The logo, made when the dialogue first opens.
    logo: Option<Logo>,
    /// Whether the language list is open.
    list_open: bool,
}

impl About {
    /// The dialogue with its language list open or closed, for the render test.
    pub fn with_list(list_open: bool) -> Self {
        About { logo: None, list_open }
    }

    /// Drop the texture of the logo, which belongs to the egui context of the last window.
    pub fn forget_logo(&mut self) {
        self.logo = None;
    }
}

/// What the user did in the dialogue this frame.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Outcome {
    pub close: bool,
    pub lang: Option<Lang>,
}

/// Turn the SVG of the logo into a white image of `pixels` by `pixels`. The window paints it in
/// the colour it wants.
fn logo_image(pixels: u32) -> Option<ColorImage> {
    use resvg::{tiny_skia, usvg};
    let tree =
        usvg::Tree::from_data(LOGO_SVG, &usvg::Options::default(), &usvg::Resolvers::default())
            .ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(pixels, pixels)?;
    let size = tree.size();
    let scale = pixels as f32 / size.width().max(size.height());
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    // Keep only how much of each pixel the logo covers.
    let white = pixmap.pixels().iter().map(|p| Color32::from_white_alpha(p.alpha())).collect();
    Some(ColorImage::new([pixels as usize, pixels as usize], white))
}

/// The texture of the logo at `side` points. It is made once, and again only when the pixel
/// density of the screen changes.
fn logo_texture(ui: &Ui, logo: &mut Option<Logo>, side: f32) -> Option<egui::TextureId> {
    let pixels = (side * ui.ctx().pixels_per_point()).ceil().max(1.0) as u32;
    if logo.as_ref().is_none_or(|kept| kept.pixels != pixels) {
        let image = logo_image(pixels)?;
        let texture = ui.ctx().load_texture("talawa-logo", image, TextureOptions::LINEAR);
        *logo = Some(Logo { pixels, texture });
    }
    logo.as_ref().map(|kept| kept.texture.id())
}

/// Draw the dialogue over the whole window, and return what the user did.
pub fn show(ui: &mut Ui, lang: Lang, grain: &TextureHandle, about: &mut About) -> Outcome {
    let origin = ui.ctx().content_rect().min;
    let whole = Rect::from_min_size(origin, vec2(pu(TOWER_W), pu(TOWER_H)));
    let mut outcome = Outcome::default();
    let list_was_open = about.list_open;
    egui::Area::new(Id::unique("about"))
        .order(Order::Foreground)
        .fixed_pos(origin)
        .fade_in(false)
        .show(ui.ctx(), |ui| contents(ui, whole, lang, grain, about, &mut outcome));
    // Escape closes the list first, and then the dialogue.
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        if about.list_open {
            about.list_open = false;
        } else {
            outcome.close = true;
        }
    }
    if outcome.close {
        about.list_open = false;
    }
    if about.list_open != list_was_open {
        ui.ctx().request_repaint();
    }
    outcome
}

fn contents(
    ui: &mut Ui,
    whole: Rect,
    lang: Lang,
    grain: &TextureHandle,
    about: &mut About,
    outcome: &mut Outcome,
) {
    let strings = lang.strings();
    let text = &strings.about;
    let panel = Rect::from_center_size(whole.center(), vec2(pu(PANEL_W), pu(PANEL_H)));
    let at = |x: f32, y: f32| panel.min + vec2(pu(x), pu(y));

    // The scrim takes every click outside the panel, and the panel takes its own.
    let scrim = ui.allocate_rect(whole, Sense::click());
    ui.interact(panel, ui.make_persistent_id("about-panel"), Sense::click());
    if scrim.clicked() {
        outcome.close = true;
    }
    ui.painter().rect_filled(whole, pu(12.0), black(0.62));

    // The panel: the face of the preamp, with its grain and its outline.
    let r = pu(12.0);
    cached(ui, "about-panel", rect_key(panel), |painter| {
        paint::rect_shadow(painter, panel, r, vec2(0.0, pu(10.0)), pu(36.0), black(0.7));
        paint::vertical_gradient(
            painter,
            panel,
            [r; 4],
            &[(0.0, fg(0.10)), (0.55, fg(0.05)), (1.0, BG)],
        );
        paint::grain(painter, grain, panel.shrink2(vec2(0.0, r / 2.0)), 0.22);
        painter.hline(panel.x_range().shrink(r), panel.top() + 0.5, Stroke::new(1.0, white(0.14)));
        painter.rect_stroke(panel, r, Stroke::new(1.0, fg(0.32)), egui::StrokeKind::Inside);
        // A line under the head, and one above the foot.
        for y in [PAD + LOGO + 16.0, PANEL_H - PAD - KEY_H - 16.0] {
            let y = at(0.0, y).y.round() + 0.5;
            painter.hline(panel.x_range().shrink(pu(PAD)), y, Stroke::new(1.0, white(0.10)));
        }
    });

    // The head: the logo, the name and the version.
    let logo_rect = Rect::from_min_size(at(PAD, PAD), vec2(pu(LOGO), pu(LOGO)));
    if let Some(texture) = logo_texture(ui, &mut about.logo, logo_rect.width()) {
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        ui.painter().image(texture, logo_rect, uv, FG);
    }
    let painter = ui.painter().clone();
    let name_x = PAD + LOGO + 18.0;
    painter.text(
        at(name_x, PAD + 22.0),
        Align2::LEFT_CENTER,
        "Control Tower",
        FontId::new(pu(30.0), theme::bold()),
        FG,
    );
    let version = text.version.replace("{version}", env!("CARGO_PKG_VERSION"));
    painter.text(
        at(name_x, PAD + 50.0),
        Align2::LEFT_CENTER,
        format!("{version}  \u{b7}  {}", text.license),
        theme::label_font(theme::medium()),
        MUTED,
    );

    // The body: what the plugin is, where the idea comes from, and what Talawa.fm is.
    let width = pu(PANEL_W - 2.0 * PAD);
    let font = FontId::new(pu(15.0), theme::medium());
    let mut top = at(PAD, PAD + LOGO + 30.0);
    for (paragraph, colour, space) in
        [(text.what, fg(0.86), 6.0), (text.inspired, fg(0.86), 14.0), (text.talawa, FG, 0.0)]
    {
        let galley = painter.layout(paragraph.to_owned(), font.clone(), colour, width);
        let height = galley.size().y;
        painter.galley(top, galley, colour);
        top.y += height + pu(space);
    }

    // The two links.
    let row = PANEL_H - PAD - KEY_H - 16.0 - 14.0 - KEY_H;
    let mut x = PAD;
    for (n, (name, url, key_w)) in
        [(text.visit, TALAWA_URL, 170.0), (text.source, SOURCE_URL, 150.0)].into_iter().enumerate()
    {
        let place = Rect::from_min_size(at(x, row), vec2(pu(key_w), pu(KEY_H)));
        let tip = TipText { name: url, ..TipText::default() };
        if flat_key(ui, place, ("about-link", n), name, Some(tip), None) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        x += key_w + 10.0;
    }

    // The foot: the language key and the Close key.
    let row = PANEL_H - PAD - KEY_H;
    painter.text(
        at(PAD, row + KEY_H / 2.0),
        Align2::LEFT_CENTER,
        text.language,
        theme::label_font(theme::semibold()),
        FG,
    );
    let language_key = Rect::from_min_size(at(PAD + 84.0, row), vec2(pu(170.0), pu(KEY_H)));
    if flat_key(ui, language_key, ("about-language", 0), strings.language, None, None) {
        about.list_open = !about.list_open;
    }
    // A small arrow at the right of the key says that it opens a list.
    cached(ui, "about-language-arrow", rect_key(language_key), |painter| {
        let tip = pos2(language_key.right() - pu(16.0), language_key.center().y - pu(3.0));
        let points = vec![tip + vec2(-pu(5.0), pu(6.0)), tip, tip + vec2(pu(5.0), pu(6.0))];
        painter.add(egui::Shape::line(points, Stroke::new(pu(2.0), BG)));
    });
    let place = Rect::from_min_size(at(PANEL_W - PAD - 110.0, row), vec2(pu(110.0), pu(KEY_H)));
    if flat_key(ui, place, ("about-close", 0), text.close, None, None) {
        outcome.close = true;
    }

    if about.list_open {
        // A click anywhere outside the list closes the list, and does nothing else.
        let outside = ui.interact(whole, ui.make_persistent_id("about-outside"), Sense::click());
        if outside.clicked() {
            about.list_open = false;
        }
        let limit = panel.right() - pu(PAD);
        if let Some(picked) = language_list(ui, language_key, limit, lang) {
            about.list_open = false;
            if picked != lang {
                outcome.lang = Some(picked);
            }
        }
    }
}

/// The list of every language, above the language key. A column holds [`ROWS`] languages, and
/// the next languages start a new column. The list never passes `limit` on its right. Returns
/// the language that was picked.
fn language_list(ui: &mut Ui, key: Rect, limit: f32, lang: Lang) -> Option<Lang> {
    let count = Lang::ALL.len();
    let columns = count.div_ceil(ROWS);
    let rows = count.min(ROWS);
    let size = vec2(
        pu(columns as f32 * COLUMN_W + 2.0 * LIST_PAD),
        pu(rows as f32 * ROW_H + 2.0 * LIST_PAD),
    );
    let left = key.left().min(limit - size.x);
    let list = Rect::from_min_size(pos2(left, key.top() - pu(6.0) - size.y), size);
    // The list takes the clicks between its rows.
    ui.interact(list, ui.make_persistent_id("about-list"), Sense::click());
    cached(ui, "about-list", rect_key(list), |painter| {
        paint::rect_shadow(painter, list, pu(6.0), vec2(0.0, pu(6.0)), pu(18.0), black(0.7));
        painter.rect_filled(list, pu(6.0), fg(0.12));
        painter.rect_stroke(list, pu(6.0), Stroke::new(1.0, fg(0.32)), egui::StrokeKind::Inside);
    });

    let mut picked = None;
    for (n, other) in Lang::ALL.into_iter().enumerate() {
        let corner = list.min
            + vec2(
                pu(LIST_PAD + (n / ROWS) as f32 * COLUMN_W),
                pu(LIST_PAD + (n % ROWS) as f32 * ROW_H),
            );
        let row = Rect::from_min_size(corner, vec2(pu(COLUMN_W), pu(ROW_H)));
        let response = ui.interact(row, ui.make_persistent_id(("about-row", n)), Sense::click());
        let (hovered, current) = (response.hovered(), other == lang);
        // The lamp of a preset key: dark, and green for the language of the window.
        cached(ui, ("about-row", n), (hovered, current, rect_key(row)), |painter| {
            if hovered {
                painter.rect_filled(row, pu(4.0), white(0.10));
            }
            let lamp = Rect::from_center_size(
                pos2(row.left() + pu(13.0), row.center().y),
                vec2(pu(10.0), pu(4.0)),
            );
            if current {
                let glow = theme::alpha(GREEN, 0.9);
                paint::rect_shadow(painter, lamp, pu(2.0), vec2(0.0, 0.0), pu(8.0), glow);
                painter.rect_filled(lamp, pu(2.0), GREEN);
            } else {
                painter.rect_filled(lamp, pu(2.0), white(0.16));
            }
        });
        ui.painter().text(
            pos2(row.left() + pu(26.0), row.center().y),
            Align2::LEFT_CENTER,
            other.strings().language,
            theme::label_font(theme::medium()),
            if current || hovered { FG } else { fg(0.80) },
        );
        if response.clicked() {
            picked = Some(other);
        }
    }
    picked
}
