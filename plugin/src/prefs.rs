//! The preferences of the user. They belong to the person and not to a project, so they live in
//! a file in the configuration folder of the system, not in the state that the host saves.
//!
//! The only preference is the language of the window. The file holds lines of `name=value`:
//!
//! ```text
//! language=fr
//! ```
//!
//! Only the editor reads and writes the file, on the thread of the window. `process()` never
//! touches it.

use crate::i18n::Lang;
use std::path::{Path, PathBuf};

/// The preference file: `Control Tower/prefs.txt` in the configuration folder of the user.
pub fn path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("Control Tower").join("prefs.txt"))
}

/// The language in the text of a preference file, if it names one that exists.
pub fn parse(text: &str) -> Option<Lang> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        if name.trim() == "language" { Lang::from_code(value.trim()) } else { None }
    })
}

/// The text of a preference file.
pub fn format(lang: Lang) -> String {
    format!("language={}\n", lang.code())
}

/// The language saved in `path`. A missing or broken file gives `None`.
pub fn load(path: &Path) -> Option<Lang> {
    parse(&std::fs::read_to_string(path).ok()?)
}

/// Save the language in `path`, and make its folder first.
pub fn save(path: &Path, lang: Lang) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, format(lang))
}

/// The language of the system, or English when the window does not have that language.
pub fn system_language() -> Lang {
    sys_locale::get_locale().and_then(|locale| Lang::from_code(&locale)).unwrap_or_default()
}

/// The language to open the window in: the saved one, or else that of the system.
pub fn language() -> Lang {
    path().and_then(|path| load(&path)).unwrap_or_else(system_language)
}

/// Remember the language. An error is logged and otherwise ignored, because the window works
/// without the file.
pub fn remember(lang: Lang) {
    let Some(path) = path() else { return };
    if let Err(error) = save(&path, lang) {
        nice_plug::nice_log!("Could not save the language in {}: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in a folder of its own, which the test removes.
    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("control-tower-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder.join("nested").join("prefs.txt")
    }

    #[test]
    fn a_saved_language_comes_back() {
        let path = scratch("round-trip");
        for lang in Lang::ALL {
            save(&path, lang).unwrap();
            assert_eq!(load(&path), Some(lang));
        }
        std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn a_missing_file_gives_nothing() {
        assert_eq!(load(&scratch("missing")), None);
    }

    #[test]
    fn a_broken_file_gives_nothing() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("language"), None);
        assert_eq!(parse("language=klingon"), None);
        assert_eq!(parse("\u{0}\u{1}=\u{2}"), None);
    }

    #[test]
    fn other_lines_and_spaces_do_not_matter() {
        assert_eq!(parse("theme=dark\n language = fr \n"), Some(Lang::Fr));
        assert_eq!(parse(&format(Lang::Fr)), Some(Lang::Fr));
    }
}
