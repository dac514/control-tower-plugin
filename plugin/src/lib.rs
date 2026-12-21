//! Control Tower as a CLAP and VST3 audio effect, for the end of a sound chain. Every control is a
//! host parameter (see [`params`]). The sound engine is in `control-tower-core`.
//!
//! `process()` reads the parameters, hands them to the engine and runs it. It never allocates,
//! locks or reads files. It always keeps the plugin awake, because the siren, the drum and the
//! crash make sound with a silent input.

pub mod editor;
pub mod i18n;
pub mod params;
pub mod prefs;
pub mod presets;
pub mod view;
pub mod window_size;

use control_tower_core::crash::Sample;
use control_tower_core::{Engine, State};
use nice_plug::{editor::dpi::LogicalSize, prelude::*};
use nice_plug_egui::{EguiEditorState, EguiNiceSettings, RepaintNotifier};
use params::TowerParams;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const WINDOW_SIZE: LogicalSize<f32> = LogicalSize::new(view::WIDTH, view::HEIGHT);

/// The four Crash samples of the web app, as 16-bit WAV files.
const CRASH_WAVS: [&[u8]; 4] = [
    include_bytes!("../assets/crash/crash-1.wav"),
    include_bytes!("../assets/crash/crash-2.wav"),
    include_bytes!("../assets/crash/crash-3.wav"),
    include_bytes!("../assets/crash/crash-4.wav"),
];

/// Decode the Crash samples. This allocates, so it runs when the plugin is made, never in
/// `process()`.
pub fn crash_samples() -> Vec<Sample> {
    CRASH_WAVS
        .iter()
        .filter_map(|bytes| {
            let reader = hound::WavReader::new(std::io::Cursor::new(*bytes)).ok()?;
            let sample_rate = reader.spec().sample_rate as f64;
            let data = reader
                .into_samples::<i16>()
                .filter_map(Result::ok)
                .map(|v| v as f32 / 32768.0)
                .collect();
            Some(Sample { data, sample_rate })
        })
        .collect()
}

/// What the window shows of the sound, from the audio thread: the peak of each band, the peak of
/// the echo, the host tempo and the length of the tape loop. Each value holds the bits of a positive f32, which sort as the
/// numbers do.
///
/// The window draws only while something moves. `drawing` says that it draws its 30 frames a
/// second now. While it is false, the window is at rest, and the audio thread wakes it when the
/// sound gets loud enough for a meter to show.
pub struct Meters {
    bands: [AtomicU32; 5],
    echo: AtomicU32,
    tempo: AtomicU32,
    /// The length of the tape loop in seconds, or 0 while Loop is off.
    tape: AtomicU32,
    drawing: AtomicBool,
}

/// The peak of a band, and of the echo, from which the audio thread wakes the window. A meter
/// shows nothing below these. The window goes to rest below half of them, so the two do not
/// wake and rest in turns.
pub const WAKE_BAND: f32 = 4e-4;
pub const WAKE_ECHO: f32 = 4e-3;

impl Default for Meters {
    fn default() -> Self {
        Meters {
            bands: Default::default(),
            echo: AtomicU32::new(0),
            tempo: AtomicU32::new((State::default().tempo as f32).to_bits()),
            tape: AtomicU32::new(0),
            drawing: AtomicBool::new(false),
        }
    }
}

impl Meters {
    fn store_max(&self, peaks: [f32; 5], echo: f32, tempo: f64, tape: f32) {
        for (m, p) in self.bands.iter().zip(peaks) {
            m.fetch_max(p.max(0.0).to_bits(), Ordering::Relaxed);
        }
        self.echo.fetch_max(echo.max(0.0).to_bits(), Ordering::Relaxed);
        self.tempo.store((tempo as f32).to_bits(), Ordering::Relaxed);
        self.tape.store(tape.to_bits(), Ordering::Relaxed);
    }

    /// The window says whether it goes on drawing or goes to rest.
    pub fn set_drawing(&self, drawing: bool) {
        self.drawing.store(drawing, Ordering::Relaxed);
    }

    /// Mark the window as drawing. Returns whether it was at rest, so the caller wakes it.
    fn wake(&self) -> bool {
        !self.drawing.swap(true, Ordering::Relaxed)
    }

    /// The band peaks since the last call.
    pub fn take(&self) -> [f32; 5] {
        std::array::from_fn(|i| f32::from_bits(self.bands[i].swap(0, Ordering::Relaxed)))
    }

    /// The peak of the echo since the last call.
    pub fn take_echo(&self) -> f32 {
        f32::from_bits(self.echo.swap(0, Ordering::Relaxed))
    }

    /// The host tempo, in beats per minute.
    pub fn tempo(&self) -> f32 {
        f32::from_bits(self.tempo.load(Ordering::Relaxed))
    }

    /// The length of the tape loop in seconds, or 0 while Loop is off.
    pub fn tape(&self) -> f32 {
        f32::from_bits(self.tape.load(Ordering::Relaxed))
    }
}

pub struct ControlTower {
    params: Arc<TowerParams>,
    meters: Arc<Meters>,
    crash: Vec<Sample>,
    engine: Option<Engine>,
    /// The last tempo the host gave, for Sync.
    tempo: f64,
    editor_state: Arc<EguiEditorState>,
    repaint_notifier: RepaintNotifier,
    initial_editor: Option<editor::TowerEditor>,
}

impl Default for ControlTower {
    fn default() -> Self {
        let params = Arc::new(TowerParams::default());
        let meters = Arc::new(Meters::default());
        Self {
            initial_editor: Some(editor::TowerEditor::new(params.clone(), meters.clone())),
            params,
            meters,
            crash: crash_samples(),
            engine: None,
            tempo: State::default().tempo,
            editor_state: EguiEditorState::from_size(WINDOW_SIZE, 1.0),
            repaint_notifier: RepaintNotifier::new(),
        }
    }
}

impl Plugin for ControlTower {
    const NAME: &'static str = "Control Tower";
    const VENDOR: &'static str = "Talawa.fm";
    const URL: &'static str = "https://github.com/dac514/talawafm-plugin";
    const EMAIL: &'static str = "dac.chartrand@gmail.com";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type Editor = window_size::TowerWindow;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        let inner = nice_plug_egui::create_egui_editor(
            self.editor_state.clone(),
            self.repaint_notifier.clone(),
            EguiNiceSettings::new(),
            self.initial_editor.take()?,
        )?;
        Some(window_size::TowerWindow::new(inner, WINDOW_SIZE))
    }

    fn activate(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        // Built here, off the audio thread, because building allocates.
        self.engine = Some(Engine::new(buffer_config.sample_rate as f64, self.crash.clone()));
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(engine) = &mut self.engine else {
            return ProcessStatus::Normal;
        };
        // A host with no tempo leaves the last one in place.
        if let Some(tempo) = context.transport().tempo
            && tempo > 0.0
        {
            self.tempo = tempo;
        }
        engine.set_state(&State { tempo: self.tempo, ..self.params.to_state() });
        engine.process(buffer.as_slice());
        let (peaks, echo) = (engine.take_meters(), engine.take_echo_meter());
        let tape = engine.loop_seconds().unwrap_or(0.0) as f32;
        let dial_moved = self.meters.tempo() != self.tempo as f32 || self.meters.tape() != tape;
        self.meters.store_max(peaks, echo, self.tempo, tape);
        // The window rests while nothing moves. Wake it when a meter has something to show, or
        // when the dial must follow a new tempo or a new loop. The notifier is one atomic flag.
        let loud = peaks.iter().any(|peak| *peak >= WAKE_BAND) || echo >= WAKE_ECHO;
        if dial_moved || (loud && self.meters.wake()) {
            self.repaint_notifier.request_repaint();
        }
        // Control Tower is a sound source too. A host that put it to sleep in a quiet moment
        // would not hear a Siren, Drum or Crash pressed in the window.
        ProcessStatus::KeepAlive
    }

    fn reset(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.reset();
        }
    }
}

impl ClapPlugin for ControlTower {
    const CLAP_ID: &'static str = "fm.talawa.control-tower";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("The dub sound system mixer of Talawa.fm: preamp, echo, siren, drum and crash");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Equalizer,
        ClapFeature::Delay,
        ClapFeature::Distortion,
        ClapFeature::Stereo,
        ClapFeature::Mono,
    ];
}

impl Vst3Plugin for ControlTower {
    const VST3_CLASS_ID: [u8; 16] = *b"TalawaCtrlTower1";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Eq,
        Vst3SubCategory::Delay,
        Vst3SubCategory::Distortion,
    ];
}

nice_export_clap!(ControlTower);
nice_export_vst3!(ControlTower);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_crash_samples_decode() {
        let samples = crash_samples();
        assert_eq!(samples.len(), 4);
        for s in &samples {
            assert_eq!(s.sample_rate, 44100.0);
            assert!(s.data.len() > 44100, "a crash lasts over a second");
            assert!(s.data.iter().any(|v| v.abs() > 0.1), "a crash is not silent");
        }
    }
}
