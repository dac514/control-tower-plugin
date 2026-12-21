//! The text of the window, in each language.
//!
//! Each language is one file with one constant of type [`Strings`]. Every field is needed, so a
//! language with a missing text does not compile.
//!
//! To add a language:
//!
//! 1. Copy `en.rs` to a new file, named after the two-letter code of the language, and translate
//!    the text.
//! 2. Add a variant to [`Lang`], and add it to [`Lang::ALL`], [`Lang::code`] and
//!    [`Lang::strings`].
//! 3. Add a scene to `plugin/tests/render.rs` and check that the labels fit.
//!
//! The names and value texts of the host parameters stay in English, because hosts store and
//! show them.

mod en;
mod fr;

/// A language of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    En,
    Fr,
}

impl Lang {
    /// Every language, in the order of the keys in the about dialogue.
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fr];

    /// The two-letter code of the language, which the preference file stores.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
        }
    }

    /// The language of a code or of a system locale, such as `fr`, `fr-CA` or `fr_CA.UTF-8`.
    pub fn from_code(code: &str) -> Option<Lang> {
        let short = code.split(['-', '_', '.']).next().unwrap_or("").to_ascii_lowercase();
        Lang::ALL.into_iter().find(|lang| lang.code() == short)
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &en::STRINGS,
            Lang::Fr => &fr::STRINGS,
        }
    }
}

/// All the text of the window in one language.
pub struct Strings {
    /// The name of the language, in the language itself.
    pub language: &'static str,
    pub labels: Labels,
    pub tips: Tips,
    /// The name and the hint of each echo preset, in the order of `presets::PRESETS`.
    pub presets: [Preset; 8],
    /// The four shapes of the siren: Wail, Pulse, Two Tone and Fall.
    pub modes: [&'static str; 4],
    pub about: About,
}

/// The labels on the faceplate.
pub struct Labels {
    /// Sub, Bass, Mid, High and Tweet.
    pub ways: [&'static str; 5],
    pub kill: &'static str,
    pub growl: &'static str,
    pub sweep: &'static str,
    pub echo: &'static str,
    pub send: &'static str,
    pub repeat: &'static str,
    pub echo_time: &'static str,
    pub fast: &'static str,
    pub slow: &'static str,
    pub erase: &'static str,
    pub level: &'static str,
    pub crash: &'static str,
    pub base: &'static str,
    pub mode: &'static str,
    pub beat: &'static str,
    pub siren: &'static str,
    pub drum: &'static str,
    /// The last step of Beat, and the value of a control that is turned off.
    pub off: &'static str,
    pub drive: &'static str,
    pub lo_cut: &'static str,
    pub hi_cut: &'static str,
    pub sync: &'static str,
    pub tape_loop: &'static str,
    pub reverse: &'static str,
    pub preset: &'static str,
}

/// The tip of one control: its full name and what it does.
pub struct Tip {
    /// In `ways` and `kill`, `{way}` stands for the name of the way.
    pub name: &'static str,
    pub text: &'static str,
}

/// The tips, which show when the mouse rests on a control.
pub struct Tips {
    pub ways: Tip,
    pub kill: Tip,
    pub growl: Tip,
    pub sweep: Tip,
    pub echo_send: Tip,
    pub send: Tip,
    pub repeat: Tip,
    pub echo_time: Tip,
    /// The Echo Time fader while Sync is on.
    pub echo_note: Tip,
    pub erase: Tip,
    pub echo_level: Tip,
    pub crash: Tip,
    pub base: Tip,
    pub mode: Tip,
    pub beat: Tip,
    pub siren_level: Tip,
    pub siren_echo: Tip,
    pub siren: Tip,
    pub drum: Tip,
    pub drive: Tip,
    pub lo_cut: Tip,
    pub hi_cut: Tip,
    pub double: Tip,
    pub sync: Tip,
    pub tape_loop: Tip,
    pub reverse: Tip,
    pub dial: Tip,
    /// The tape of a loop, in the value of the dial tip: "Loop 945 ms, tape 420 ms".
    pub tape: &'static str,
    /// How to turn a knob, under the tip of each knob.
    pub turn: &'static str,
    /// How to move the fader, under its tip.
    pub slide: &'static str,
    /// The tip of the [i] key.
    pub about: &'static str,
}

/// An echo preset: the name on its key, and what it sounds like.
pub struct Preset {
    pub name: &'static str,
    pub hint: &'static str,
}

/// The text of the about dialogue.
pub struct About {
    /// `{version}` stands for the version number.
    pub version: &'static str,
    /// What the plugin is.
    pub what: &'static str,
    /// Where the idea comes from.
    pub inspired: &'static str,
    /// What Talawa.fm is.
    pub talawa: &'static str,
    /// The key that opens https://talawa.fm.
    pub visit: &'static str,
    /// The key that opens the repo.
    pub source: &'static str,
    pub license: &'static str,
    /// The label before the language keys.
    pub language: &'static str,
    pub close: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tips(t: &Tips) -> Vec<&Tip> {
        vec![
            &t.ways,
            &t.kill,
            &t.growl,
            &t.sweep,
            &t.echo_send,
            &t.send,
            &t.repeat,
            &t.echo_time,
            &t.echo_note,
            &t.erase,
            &t.echo_level,
            &t.crash,
            &t.base,
            &t.mode,
            &t.beat,
            &t.siren_level,
            &t.siren_echo,
            &t.siren,
            &t.drum,
            &t.drive,
            &t.lo_cut,
            &t.hi_cut,
            &t.double,
            &t.sync,
            &t.tape_loop,
            &t.reverse,
            &t.dial,
        ]
    }

    /// Every text of a language, for the checks below.
    fn all(s: &Strings) -> Vec<&'static str> {
        let l = &s.labels;
        let a = &s.about;
        let mut texts = vec![
            s.language,
            l.kill,
            l.growl,
            l.sweep,
            l.echo,
            l.send,
            l.repeat,
            l.echo_time,
            l.fast,
            l.slow,
            l.erase,
            l.level,
            l.crash,
            l.base,
            l.mode,
            l.beat,
            l.siren,
            l.drum,
            l.off,
            l.drive,
            l.lo_cut,
            l.hi_cut,
            l.sync,
            l.tape_loop,
            l.reverse,
            l.preset,
            s.tips.turn,
            s.tips.slide,
            s.tips.about,
            a.version,
            a.what,
            a.inspired,
            a.talawa,
            a.visit,
            a.source,
            a.license,
            a.language,
            a.close,
        ];
        texts.extend(l.ways);
        texts.extend(s.modes);
        texts.extend(tips(&s.tips).into_iter().flat_map(|tip| [tip.name, tip.text]));
        texts.extend(s.presets.iter().flat_map(|preset| [preset.name, preset.hint]));
        texts
    }

    #[test]
    fn no_text_is_empty() {
        for lang in Lang::ALL {
            for text in all(lang.strings()) {
                assert!(!text.trim().is_empty(), "{lang:?} has an empty text");
                assert_eq!(text, text.trim(), "{lang:?}: {text:?} has spaces at an end");
            }
        }
    }

    #[test]
    fn the_placeholders_are_kept() {
        for lang in Lang::ALL {
            let s = lang.strings();
            assert!(s.tips.ways.name.contains("{way}"), "{lang:?}");
            assert!(s.tips.kill.name.contains("{way}"), "{lang:?}");
            assert!(s.about.version.contains("{version}"), "{lang:?}");
        }
    }

    #[test]
    fn the_codes_are_unique_and_come_back() {
        for (i, lang) in Lang::ALL.into_iter().enumerate() {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
            assert_eq!(lang.code().len(), 2);
            assert!(Lang::ALL[..i].iter().all(|other| other.code() != lang.code()));
            assert!(
                Lang::ALL[..i]
                    .iter()
                    .all(|other| other.strings().language != lang.strings().language)
            );
        }
    }

    #[test]
    fn a_system_locale_gives_its_language() {
        assert_eq!(Lang::from_code("fr-CA"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("fr_FR.UTF-8"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("EN-us"), Some(Lang::En));
        assert_eq!(Lang::from_code("tlh"), None);
        assert_eq!(Lang::from_code(""), None);
    }

    #[test]
    fn the_first_preset_keeps_its_name_in_english() {
        assert_eq!(Lang::En.strings().presets[0].name, crate::presets::PRESETS[0].name);
    }
}
