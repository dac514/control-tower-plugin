//! Draw the window offscreen and save it as PNG files in `target/ui/`. Run with
//! `cargo test -p control-tower --test render -- --ignored` (it needs a GPU adapter, or a software
//! Vulkan driver).

use control_tower::editor::{Readings, model};
use control_tower::i18n::Lang;
use control_tower::params::{EchoNote, SirenMode, TowerParams};
use control_tower::view::{HEIGHT, View, WIDTH, theme};
use egui_kittest::Harness;
use nice_plug::params::{InternalParamMut, Param};

/// Set a parameter as a host would, before the window is drawn.
fn set<P: Param + InternalParamMut>(p: &P, value: P::Plain) {
    unsafe { p._internal_set_plain_value(value) };
}

/// What a scene shows besides the parameters.
#[derive(Clone, Copy)]
struct Scene {
    readings: Readings,
    scale: f32,
    lang: Lang,
    /// Whether the about dialogue is open.
    about: bool,
    /// Whether the language list of the about dialogue is open.
    languages: bool,
    /// Where the mouse rests, in layout units, so that a tip shows.
    hover: Option<(f32, f32)>,
    /// Whether the mouse button goes down there and stays down. No tip may show then.
    press: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            readings: Readings::default(),
            scale: 1.0,
            lang: Lang::En,
            about: false,
            languages: false,
            hover: None,
            press: false,
        }
    }
}

/// Render the window with the parameters set by `setup`.
fn render(name: &str, scene: Scene, setup: impl Fn(&TowerParams)) {
    let params = TowerParams::default();
    setup(&params);
    let view = if scene.about { View::with_about(scene.languages) } else { View::default() };
    let mut harness = Harness::builder()
        .with_size(egui::vec2(WIDTH, HEIGHT))
        .with_pixels_per_point(scene.scale)
        .wgpu()
        .build_ui_state(
            |ui, (view, fonts): &mut (View, bool)| {
                // The fonts are installed on the first frame and used from the next one.
                if !*fonts {
                    theme::install(ui.ctx());
                    *fonts = true;
                    ui.ctx().request_repaint();
                    return;
                }
                view.show(ui, &model(&params, scene.readings, scene.lang));
            },
            (view, false),
        );
    harness.run();
    if let Some((x, y)) = scene.hover {
        // A tip shows after the mouse has rested for a moment.
        let at = egui::pos2(theme::pu(x), theme::pu(y));
        harness.hover_at(at);
        harness.run_steps(12);
        if scene.press {
            harness.drag_at(at);
            harness.run_steps(12);
        }
    }
    let image = harness.render().expect("render");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/ui");
    std::fs::create_dir_all(&dir).unwrap();
    image.save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
#[ignore = "needs a GPU adapter; run by hand"]
fn render_scenes() {
    let quiet = Scene::default();
    render("default", quiet, |_| {});
    // Music playing, Mid killed, Send on, a Sweep step, and Base 4 in Two Tone.
    let levels = Readings { meters: [0.9, 0.7, 0.5, 0.35, 0.2], echo: 0.45, ..quiet.readings };
    let playing = Scene { readings: levels, ..quiet };
    render("playing", playing, |p| {
        set(&p.kill_mid, true);
        set(&p.send, true);
        set(&p.sweep, 3);
        set(&p.base, 4);
        set(&p.siren_mode, SirenMode::TwoTone);
        set(&p.growl, 0.5);
    });
    render("default_150", Scene { scale: 1.5, ..quiet }, |_| {});
    // Siren and Erase held, at 150% to see the lit buttons.
    render("held_150", Scene { scale: 1.5, ..quiet }, |p| {
        set(&p.siren, true);
        set(&p.erase, true);
        set(&p.send, true);
    });
    // The tape deck row: Sync at 140 BPM with x2, a loop held, and a loud echo. The tape of the
    // loop is 0.35 s, so its mark stands apart from the pointer.
    let deck = |p: &TowerParams| {
        set(&p.echo_sync, true);
        set(&p.echo_note, EchoNote::N8D);
        set(&p.echo_x2, true);
        set(&p.echo_loop, true);
        set(&p.echo_reverse, true);
        set(&p.echo_drive, 0.6);
        set(&p.echo_lo_cut, 400.0);
        set(&p.echo_hi_cut, 2500.0);
    };
    let loud = Readings { echo: 0.95, tempo: 140.0, tape: 0.35, ..levels };
    let loud = Scene { readings: loud, ..quiet };
    render("deck", loud, deck);
    render("deck_150", Scene { scale: 1.5, ..loud }, deck);
    // Sync with a triplet at a slow tempo, and x2 in free time.
    let slow = Readings { echo: 0.3, tempo: 72.0, ..quiet.readings };
    render("deck_triplet", Scene { readings: slow, ..quiet }, |p| {
        set(&p.echo_sync, true);
        set(&p.echo_note, EchoNote::N4T);
    });
    let ringing = Readings { echo: 0.6, ..quiet.readings };
    render("deck_x2", Scene { readings: ringing, ..quiet }, |p| set(&p.echo_x2, true));
    // Sync and x2 with a half note at 127 BPM: the green note sits under the pointer at 1.89 s.
    let groove = Readings { echo: 0.3, tempo: 127.0, ..quiet.readings };
    render("deck_sync_x2", Scene { readings: groove, ..quiet }, |p| {
        set(&p.echo_sync, true);
        set(&p.echo_note, EchoNote::N2);
        set(&p.echo_x2, true);
    });

    // Sync and x2 with a half note at 75 BPM: 3.2 s, still on the beat.
    let dub = Readings { echo: 0.3, tempo: 75.0, ..quiet.readings };
    let half_x2 = |p: &TowerParams| {
        set(&p.echo_sync, true);
        set(&p.echo_note, EchoNote::N2);
        set(&p.echo_x2, true);
    };
    render("deck_sync_x2_75", Scene { readings: dub, ..quiet }, half_x2);
    // The same at 50 BPM: 4.8 s does not fit. The pointer is pinned and the end stop is red.
    let crawl = Readings { echo: 0.3, tempo: 50.0, ..quiet.readings };
    render("deck_pinned", Scene { readings: crawl, ..quiet }, half_x2);
    // 1/32 at 200 BPM is 38 ms, shorter than the dial: the note stands at the start.
    let fast = Readings { echo: 0.3, tempo: 200.0, ..quiet.readings };
    render("deck_short", Scene { readings: fast, ..quiet }, |p| {
        set(&p.echo_sync, true);
        set(&p.echo_note, EchoNote::N32);
    });

    // The window in French, to see that every label fits.
    render("deck_pinned_fr", Scene { readings: crawl, lang: Lang::Fr, ..quiet }, half_x2);
    render("default_fr", Scene { lang: Lang::Fr, ..quiet }, |_| {});
    render("deck_fr", Scene { lang: Lang::Fr, ..loud }, deck);

    // The about dialogue, in each language.
    render("about", Scene { about: true, ..quiet }, |_| {});
    render("about_fr", Scene { about: true, lang: Lang::Fr, ..quiet }, |_| {});
    render("about_150", Scene { about: true, scale: 1.5, ..quiet }, |_| {});
    let list = Scene { about: true, languages: true, lang: Lang::Fr, ..quiet };
    render("about_languages", list, |_| {});

    // A tip: the mouse rests on the Loop key, then on the Mode knob in French.
    render("tip_loop", Scene { hover: Some((575.0, 314.0)), ..quiet }, |_| {});
    render("tip_mode_fr", Scene { hover: Some((880.0, 184.0)), lang: Lang::Fr, ..quiet }, |_| {});
    // The tip of the dial while Loop is on: the time of one pass and the length of the tape.
    render("tip_dial", Scene { hover: Some((900.0, 300.0)), ..loud }, deck);
    render("tip_dial_fr", Scene { hover: Some((900.0, 300.0)), lang: Lang::Fr, ..loud }, deck);
    // The Siren held down: it is lit, and no tip lies over it.
    render("tip_held", Scene { hover: Some((1164.0, 184.0)), press: true, ..quiet }, |_| {});
}
