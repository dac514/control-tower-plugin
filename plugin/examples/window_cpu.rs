//! Measure how much CPU one frame of the window costs, without a host and without a GPU. Run it
//! with `cargo run --release -p control-tower --example window_cpu`.
//!
//! A frame has two parts on the CPU: the window code makes its shapes, and egui turns the shapes
//! into triangles. The host then sends the triangles to the GPU, which this does not measure.
//! The load is for 30 frames a second, in percent of one core.

use control_tower::editor::{Readings, model};
use control_tower::i18n::Lang;
use control_tower::params::TowerParams;
use control_tower::view::{HEIGHT, View, WIDTH, theme};
use egui::{Pos2, RawInput, Rect, vec2};
use std::time::Instant;

const FRAMES: usize = 300;

fn main() {
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT));
    let input = || RawInput { screen_rect: Some(screen), ..Default::default() };
    // The fonts are installed on the first frame and used from the next one.
    let mut first = ctx.run_ui(input(), |ui| theme::install(ui.ctx()));
    first.textures_delta.clear();
    let params = TowerParams::default();
    let mut view = View::default();
    let build = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("{build} build, {WIDTH:.0} by {HEIGHT:.0} points");
    for (name, moving) in [("nothing moves", false), ("the meters move", true)] {
        let (mut shapes, mut triangles) = (0, 0);
        let (mut made, mut turned) = (0.0, 0.0);
        for frame in 0..FRAMES + 10 {
            let level = if moving { 0.5 + 0.4 * (frame as f32 * 0.3).sin() } else { 0.0 };
            let readings = Readings { meters: [level; 5], echo: level, ..Readings::default() };
            let m = model(&params, readings, Lang::En);
            let start = Instant::now();
            let output = ctx.run_ui(input(), |ui| {
                view.show(ui, &m);
            });
            let middle = Instant::now();
            shapes = output.shapes.len();
            let mut output = output;
            output.textures_delta.clear();
            let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
            let end = Instant::now();
            triangles = primitives
                .iter()
                .map(|p| match &p.primitive {
                    egui::epaint::Primitive::Mesh(mesh) => mesh.indices.len() / 3,
                    egui::epaint::Primitive::Callback(_) => 0,
                })
                .sum();
            // The first frames fill the caches of egui.
            if frame >= 10 {
                made += (middle - start).as_secs_f64();
                turned += (end - middle).as_secs_f64();
            }
        }
        let ms = |seconds: f64| 1000.0 * seconds / FRAMES as f64;
        let load = (ms(made) + ms(turned)) * 30.0 / 10.0;
        println!("{name:<16} {shapes:>4} shapes, {triangles:>6} triangles");
        println!("    {:.2} ms to make the shapes", ms(made));
        println!("    {:.2} ms to turn them into triangles", ms(turned));
        println!("    {load:.1}% of one core at 30 frames a second");
    }
}
