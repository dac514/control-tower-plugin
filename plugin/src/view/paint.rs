//! Drawing helpers for the CSS effects of the web app, which egui does not have: linear, radial
//! and conic gradients, soft shadows, glows, round line caps and the paper grain.
//!
//! These effects need many triangles: one frame of the window has about 50 000. Making them
//! again 30 times a second is slow. So [`cached`] keeps the triangles of each control and makes
//! them again only when the control changes. Keep the count of triangles low too, because egui
//! copies every one of them on every frame: a soft shadow is one mesh, not a pile of layers.

use egui::epaint::{Mesh, PathStroke, Primitive};
use egui::{
    Color32, ColorImage, Context, Id, LayerId, Order, Painter, Pos2, Rect, Shape, Stroke,
    TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2,
};
use std::f32::consts::TAU;
use std::hash::Hash;
use std::sync::Arc;

/// The triangles of one control, and the key of the state they were made for.
#[derive(Clone)]
struct Kept {
    key: u64,
    meshes: Arc<[Arc<Mesh>]>,
}

/// A rectangle as a part of a [`cached`] key.
pub fn rect_key(rect: Rect) -> [u32; 4] {
    [rect.min.x, rect.min.y, rect.max.x, rect.max.y].map(f32::to_bits)
}

/// Draw a part of the window that changes only when `key` changes. The first time, and after
/// each change of `key`, `draw` makes the shapes and egui turns them into triangles. Every other
/// frame reuses those triangles, which costs almost nothing. `slot` names the part.
///
/// `key` must hold everything that `draw` reads: values, colours, the hover state and the place.
/// `draw` must not draw text, because the triangles of text point into a font image that egui
/// may rebuild.
pub fn cached(
    ui: &Ui,
    slot: impl Hash + std::fmt::Debug,
    key: impl Hash,
    draw: impl FnOnce(&Painter),
) {
    let ctx = ui.ctx();
    let scale = ctx.pixels_per_point();
    let id = Id::unique(("kept", slot));
    let key = egui::util::hash((key, scale.to_bits()));
    let kept = ctx.data(|d| d.get_temp::<Kept>(id)).filter(|kept| kept.key == key);
    let kept = kept.unwrap_or_else(|| {
        // Draw on a layer of its own, take the shapes back out, and turn them into triangles.
        let layer = LayerId::new(Order::Background, Id::unique("kept-scratch"));
        draw(&ctx.layer_painter(layer));
        let shapes = ctx.graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            let shapes = list.all_entries().cloned().collect();
            *list = Default::default();
            shapes
        });
        let meshes = ctx
            .tessellate(shapes, scale)
            .into_iter()
            .filter_map(|clipped| match clipped.primitive {
                Primitive::Mesh(mesh) => Some(Arc::new(mesh)),
                Primitive::Callback(_) => None,
            })
            .collect();
        let kept = Kept { key, meshes };
        ctx.data_mut(|d| d.insert_temp(id, kept.clone()));
        kept
    });
    let painter = ui.painter();
    for mesh in kept.meshes.iter() {
        painter.add(Shape::Mesh(mesh.clone()));
    }
}

/// A gradient stop: its place from 0 to 1, and its colour.
pub type Stop = (f32, Color32);

/// The colour of a gradient at `t`, mixed in sRGB as CSS does.
pub fn sample(stops: &[Stop], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let Some(&(first_t, first)) = stops.first() else { return Color32::TRANSPARENT };
    if t <= first_t {
        return first;
    }
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t <= t1 {
            let f = if t1 > t0 { (t - t0) / (t1 - t0) } else { 1.0 };
            let a = c0.to_srgba_unmultiplied();
            let b = c1.to_srgba_unmultiplied();
            let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * f).round() as u8;
            return Color32::from_rgba_unmultiplied(m(0), m(1), m(2), m(3));
        }
    }
    stops[stops.len() - 1].1
}

/// Scale the opacity of a colour, as CSS `opacity` does.
pub fn fade(c: Color32, opacity: f32) -> Color32 {
    c.gamma_multiply(opacity)
}

/// The left and right edge of a rounded rectangle at height `y`. `radii` are top-left,
/// top-right, bottom-right and bottom-left.
fn row_extent(rect: Rect, radii: [f32; 4], y: f32) -> (f32, f32) {
    let inset = |r: f32, dy: f32| {
        if dy < r { r - (r * r - (r - dy) * (r - dy)).max(0.0).sqrt() } else { 0.0 }
    };
    let from_top = y - rect.top();
    let from_bottom = rect.bottom() - y;
    let left = inset(radii[0], from_top).max(inset(radii[3], from_bottom));
    let right = inset(radii[1], from_top).max(inset(radii[2], from_bottom));
    (rect.left() + left, rect.right() - right)
}

/// A rounded rectangle filled with a vertical gradient, top to bottom.
pub fn vertical_gradient(painter: &Painter, rect: Rect, radii: [f32; 4], stops: &[Stop]) {
    let mut ys: Vec<f32> = stops.iter().map(|(t, _)| rect.top() + t * rect.height()).collect();
    // Rows through the rounded corners, so the edge follows the curve.
    let r = radii.iter().cloned().fold(0.0, f32::max);
    let steps = (r / 1.5).ceil() as usize;
    for i in 0..=steps {
        let d = r * i as f32 / steps.max(1) as f32;
        ys.push(rect.top() + d);
        ys.push(rect.bottom() - d);
    }
    ys.retain(|y| *y >= rect.top() && *y <= rect.bottom());
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let mut mesh = Mesh::default();
    for (i, &y) in ys.iter().enumerate() {
        let (l, r) = row_extent(rect, radii, y);
        let c = sample(stops, (y - rect.top()) / rect.height());
        mesh.colored_vertex(pos2(l, y), c);
        mesh.colored_vertex(pos2(r, y), c);
        if i > 0 {
            let k = 2 * i as u32;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k + 1, k);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// A rectangle filled with a horizontal gradient, left to right. The rectangle is drawn with
/// square corners and then a rounded mask is not needed: the callers keep it small.
pub fn horizontal_gradient(painter: &Painter, rect: Rect, radius: f32, stops: &[Stop]) {
    let mut xs: Vec<f32> = stops.iter().map(|(t, _)| rect.left() + t * rect.width()).collect();
    let steps = (radius / 1.0).ceil() as usize;
    for i in 0..=steps {
        let d = radius * i as f32 / steps.max(1) as f32;
        xs.push(rect.left() + d);
        xs.push(rect.right() - d);
    }
    xs.retain(|x| *x >= rect.left() && *x <= rect.right());
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let flipped =
        Rect::from_min_max(pos2(rect.top(), rect.left()), pos2(rect.bottom(), rect.right()));
    let mut mesh = Mesh::default();
    for (i, &x) in xs.iter().enumerate() {
        let (t, b) = row_extent(flipped, [radius; 4], x);
        let c = sample(stops, (x - rect.left()) / rect.width());
        mesh.colored_vertex(pos2(x, t), c);
        mesh.colored_vertex(pos2(x, b), c);
        if i > 0 {
            let k = 2 * i as u32;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k + 1, k);
        }
    }
    painter.add(Shape::mesh(mesh));
}

const DISC_SEGMENTS: usize = 72;

fn unit(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

/// A disc filled with a CSS linear gradient at `css_deg` (0 points up, 90 points right).
pub fn disc_linear(painter: &Painter, center: Pos2, radius: f32, css_deg: f32, stops: &[Stop]) {
    let a = css_deg.to_radians();
    let dir = vec2(a.sin(), -a.cos());
    // The CSS gradient line of a square box of side 2r.
    let half = radius * (a.sin().abs() + a.cos().abs());
    let t = |p: Pos2| 0.5 + (p - center).dot(dir) / (2.0 * half);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, sample(stops, 0.5));
    for i in 0..=DISC_SEGMENTS {
        let p = center + unit(TAU * i as f32 / DISC_SEGMENTS as f32) * radius;
        mesh.colored_vertex(p, sample(stops, t(p)));
        if i > 0 {
            mesh.add_triangle(0, i as u32, i as u32 + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// A disc filled with a radial gradient whose centre is at `focus`. The rings move from the focus
/// at the first stop to the disc centre at the last. A ring sits at each stop and at each sixth
/// of the way, which is as many as the eye needs.
pub fn disc_radial(painter: &Painter, center: Pos2, radius: f32, focus: Pos2, stops: &[Stop]) {
    let segments = 48;
    let mut places: Vec<f32> = (1..=6).map(|k| k as f32 / 6.0).collect();
    places.extend(stops.iter().map(|(t, _)| *t).filter(|t| *t > 0.0 && *t < 1.0));
    places.sort_by(f32::total_cmp);
    places.dedup_by(|a, b| (*a - *b).abs() < 0.02);
    let outline = |t: f32| -> Vec<Pos2> {
        let c = focus + (center - focus) * t;
        (0..segments).map(|i| c + unit(TAU * i as f32 / segments as f32) * radius * t).collect()
    };
    let mut mesh = Mesh::default();
    let mut inner = outline(places[0]);
    let mut inner_c = sample(stops, places[0]);
    // The middle runs from the colour at the focus to the first ring.
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(focus, sample(stops, 0.0));
    for &p in &inner {
        mesh.colored_vertex(p, inner_c);
    }
    for i in 0..segments as u32 {
        mesh.add_triangle(base, base + 1 + i, base + 1 + (i + 1) % segments as u32);
    }
    for &t in &places[1..] {
        let (outer, outer_c) = (outline(t), sample(stops, t));
        band(&mut mesh, &inner, inner_c, &outer, outer_c);
        (inner, inner_c) = (outer, outer_c);
    }
    painter.add(Shape::mesh(mesh));
}

/// A ring from `inner` to `outer`, coloured by a CSS conic gradient that starts at `from_deg`.
pub fn conic_ring(
    painter: &Painter,
    center: Pos2,
    inner: f32,
    outer: f32,
    from_deg: f32,
    stops: &[Stop],
) {
    let n = 96;
    let mut mesh = Mesh::default();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = (from_deg - 90.0).to_radians() + TAU * t;
        let c = sample(stops, t);
        mesh.colored_vertex(center + unit(a) * inner, c);
        mesh.colored_vertex(center + unit(a) * outer, c);
        if i > 0 {
            let k = 2 * i as u32;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k + 1, k);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// A soft shadow is drawn as this many layers, each a little larger than the one above it. The
/// layers are not drawn one by one: [`shadow_alpha`] gives what they add up to.
const SHADOW_LAYERS: usize = 8;
/// The rings of a shadow, as steps of an eighth of the blur from its inner edge. A ring every
/// two steps is smooth enough.
const SHADOW_RINGS: [usize; 5] = [0, 2, 4, 6, 8];

/// How far layer `i` of a shadow reaches past the edge of its shape, for a blur of 1.
fn layer_reach(i: usize) -> f32 {
    0.5 - (i as f32 + 0.5) / SHADOW_LAYERS as f32
}

/// The colour of a shadow at `grow` past the edge of its shape, for a blur of `blur`. It is what
/// the layers that reach that far add up to. A layer that would be smaller than nothing does not
/// count: `floor` is the most that a layer can shrink.
fn shadow_colour(c: Color32, grow: f32, blur: f32, floor: f32) -> Color32 {
    let one = (c.a() as f32 / 255.0) * 1.6 / SHADOW_LAYERS as f32;
    let over = (0..SHADOW_LAYERS)
        .map(|i| layer_reach(i) * blur)
        .filter(|&reach| reach > grow && reach > floor)
        .count();
    let alpha = 1.0 - (1.0 - one.min(1.0)).powi(over as i32);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha * 255.0).round() as u8)
}

/// Join two closed outlines with the same number of points by a band of triangles. Each has
/// one colour.
fn band(mesh: &mut Mesh, inner: &[Pos2], inner_c: Color32, outer: &[Pos2], outer_c: Color32) {
    let base = mesh.vertices.len() as u32;
    let n = inner.len() as u32;
    for (&a, &b) in inner.iter().zip(outer) {
        mesh.colored_vertex(a, inner_c);
        mesh.colored_vertex(b, outer_c);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.add_triangle(base + 2 * i, base + 2 * i + 1, base + 2 * j + 1);
        mesh.add_triangle(base + 2 * i, base + 2 * j + 1, base + 2 * j);
    }
}

/// Fill a closed outline around `center` with one colour.
fn fan(mesh: &mut Mesh, center: Pos2, outline: &[Pos2], c: Color32) {
    let base = mesh.vertices.len() as u32;
    let n = outline.len() as u32;
    mesh.colored_vertex(center, c);
    for &p in outline {
        mesh.colored_vertex(p, c);
    }
    for i in 0..n {
        mesh.add_triangle(base, base + 1 + i, base + 1 + (i + 1) % n);
    }
}

/// A soft shadow, as rings of triangles that fade outwards. `outline` gives the outline of the
/// shape grown by a length, always with the same number of points. `least` is the most that the
/// shape can shrink before nothing is left of it.
fn shadow(
    painter: &Painter,
    center: Pos2,
    blur: f32,
    least: f32,
    c: Color32,
    outline: impl Fn(f32) -> Vec<Pos2>,
) {
    let grow = |ring: usize| (-blur / 2.0 + blur * ring as f32 / 8.0).max(least);
    let colour = |ring: usize| shadow_colour(c, grow(ring), blur, least);
    let mut mesh = Mesh::default();
    let mut inner = outline(grow(SHADOW_RINGS[0]));
    fan(&mut mesh, center, &inner, colour(SHADOW_RINGS[0]));
    for pair in SHADOW_RINGS.windows(2) {
        let outer = outline(grow(pair[1]));
        band(&mut mesh, &inner, colour(pair[0]), &outer, colour(pair[1]));
        inner = outer;
    }
    painter.add(Shape::mesh(mesh));
}

/// A soft shadow under a disc: `0 offset blur colour` in CSS.
pub fn disc_shadow(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    offset: Vec2,
    blur: f32,
    c: Color32,
) {
    let center = center + offset;
    let segments = 40;
    shadow(painter, center, blur, -radius, c, |grow| {
        let r = (radius + grow).max(0.0);
        (0..segments).map(|i| center + unit(TAU * i as f32 / segments as f32) * r).collect()
    });
}

/// A soft shadow under a rounded rectangle.
pub fn rect_shadow(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    offset: Vec2,
    blur: f32,
    c: Color32,
) {
    let rect = rect.translate(offset);
    let least = -rect.width().min(rect.height()) / 2.0;
    shadow(painter, rect.center(), blur, least, c, |grow| {
        let grown = rect.expand(grow);
        // A corner never has a larger radius than the rectangle has room for.
        let r = (radius + grow.max(0.0)).min(grown.width() / 2.0).min(grown.height() / 2.0);
        let corners = [
            (pos2(grown.right() - r, grown.bottom() - r), 0.0),
            (pos2(grown.left() + r, grown.bottom() - r), 0.25),
            (pos2(grown.left() + r, grown.top() + r), 0.5),
            (pos2(grown.right() - r, grown.top() + r), 0.75),
        ];
        let steps = 6;
        corners
            .into_iter()
            .flat_map(|(corner, turn)| {
                (0..=steps).map(move |i| {
                    corner + unit(TAU * (turn + 0.25 * i as f32 / steps as f32)) * r.max(0.0)
                })
            })
            .collect()
    });
}

/// A line with round caps, as SVG `stroke-linecap: round`.
pub fn capsule(painter: &Painter, a: Pos2, b: Pos2, width: f32, c: Color32) {
    painter.line_segment([a, b], Stroke::new(width, c));
    painter.circle_filled(a, width / 2.0, c);
    painter.circle_filled(b, width / 2.0, c);
}

/// An arc on a knob, from knob value `t0` to `t1`. Value 0 is at 7:30 on a clock face and 1 at
/// 4:30, as the SVG path of the web app.
pub fn knob_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    t0: f32,
    t1: f32,
    width: f32,
    c: Color32,
) {
    if t1 <= t0 {
        return;
    }
    let n = ((t1 - t0) * 64.0).ceil().max(2.0) as usize;
    let points = (0..=n)
        .map(|i| {
            let t = t0 + (t1 - t0) * i as f32 / n as f32;
            center + knob_dir(t) * radius
        })
        .collect();
    painter.add(Shape::line(points, PathStroke::new(width, c)));
}

/// The direction of a knob value: 0 is -135 degrees from up, 1 is +135 degrees.
pub fn knob_dir(t: f32) -> Vec2 {
    let a = (-135.0 + 270.0 * t).to_radians();
    vec2(a.sin(), -a.cos())
}

/// The paper grain of the web app: white specks on a 256 point tile. Its alpha follows the SVG
/// filter of the CSS: `2.4 * noise - 1.25`.
pub fn grain_texture(ctx: &Context) -> TextureHandle {
    let size = 256;
    let mut seed: u32 = 0x5eed_1234;
    let mut rand = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32
    };
    let pixels = (0..size * size)
        .map(|_| {
            // The sum of three uniform values is close to the bell curve of fractal noise.
            let n = 0.5 + (rand() + rand() + rand() - 1.5) * 0.24;
            let a = (2.4 * n - 1.25).clamp(0.0, 1.0);
            Color32::from_white_alpha((a * 255.0) as u8)
        })
        .collect();
    let image = ColorImage::new([size, size], pixels);
    let options =
        TextureOptions { wrap_mode: egui::TextureWrapMode::Repeat, ..TextureOptions::NEAREST };
    ctx.load_texture("tower-grain", image, options)
}

/// Tile the grain over a rectangle, at an opacity.
pub fn grain(painter: &Painter, texture: &TextureHandle, rect: Rect, opacity: f32) {
    let tile = texture.size_vec2();
    let uv = Rect::from_min_size(Pos2::ZERO, vec2(rect.width() / tile.x, rect.height() / tile.y));
    let mut mesh = Mesh::with_texture(texture.id());
    mesh.add_rect_with_uv(rect, uv, Color32::from_white_alpha((opacity * 255.0) as u8));
    painter.add(Shape::mesh(mesh));
}
