//! The languages' names, as the language dropdown on the Settings card lists them.

use crate::settings::Locale;
use vellum_messages::Msg;

/// The language's name in that language. Japanese is named in English, because no bundled font
/// has Japanese characters, which would be drawn as the missing-character glyph.
pub(super) fn native(locale: Locale) -> Msg {
    match locale {
        Locale::English => Msg::screen_language_english(),
        Locale::Japanese => Msg::screen_language_japanese(),
        Locale::French => Msg::screen_language_french(),
        Locale::Italian => Msg::screen_language_italian(),
        Locale::German => Msg::screen_language_german(),
        Locale::Spanish => Msg::screen_language_spanish(),
    }
}
