//! The window's language: German or English (the same scheme as FormPly3D).
//! place in the code in both languages: [`t!`] for a fixed text, [`tf!`] for one with values in
//! it, [`Text`] for a text kept in a table. Nothing is looked up or matched at run time.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// The window speaks English.
pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn set_english(on: bool) {
    ENGLISH.store(on, Ordering::Relaxed);
}

/// A text in both languages, for tables of choices and names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    pub de: &'static str,
    pub en: &'static str,
}

impl Text {
    pub const fn new(de: &'static str, en: &'static str) -> Self {
        Text { de, en }
    }

    /// The text in the window's language.
    pub fn get(self) -> &'static str {
        pick(self.de, self.en)
    }
}

impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.get())
    }
}

impl From<Text> for egui::WidgetText {
    fn from(t: Text) -> Self {
        t.get().into()
    }
}

impl From<Text> for String {
    fn from(t: Text) -> Self {
        t.get().to_string()
    }
}

/// `de` or `en`, as the window speaks.
pub fn pick<'a>(de: &'a str, en: &'a str) -> &'a str {
    if english() { en } else { de }
}


/// A fixed text in the window's language: `t!("Abbrechen", "Cancel")`.
macro_rules! t {
    ($de:literal, $en:literal) => {
        $crate::i18n::pick($de, $en)
    };
}

/// A text with values in it, in the window's language: `tf!("{n} Modelle", "{n} models")`.
macro_rules! tf {
    ($de:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::english() { format!($en $(, $arg)*) } else { format!($de $(, $arg)*) }
    };
}
