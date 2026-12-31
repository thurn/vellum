//! The icons that card and prompt text name with mana notation.

use std::borrow::Cow;

use kit_base::tokens::symbol;
use kit_base::typography::fonts::Font;
use kit_text::text::InlineIcon;
use kit_ui::widgets::icons::PAWPRINT;

/// Looks up a mana symbol or a card type icon by name. Unknown symbols show their own letters.
#[must_use]
pub fn icon(name: &str) -> InlineIcon<'_> {
    // A hybrid Phyrexian symbol such as "R/G/P" is the Phyrexian symbols of its two colors.
    if let Some((first, second)) = (name.strip_suffix("/P")).and_then(|pair| pair.split_once('/')) {
        return InlineIcon {
            other: Some(Box::new(icon(phyrexian(second)))),
            ..icon(phyrexian(first))
        };
    }
    // A hybrid symbol such as "B/G" or "2/W" is its two halves' icons, one beside the other.
    if let Some((first, second)) = name.split_once('/').filter(|(_, half)| *half != "P") {
        return InlineIcon {
            other: Some(Box::new(icon(second))),
            ..icon(first)
        };
    }
    // A pawprint is not mana: it has no disc, and takes the color of the words around it.
    if name == "P" {
        return InlineIcon {
            glyph: (Cow::Borrowed(""), None),
            background: [0; 4],
            ink: symbol::INK,
            other: None,
            art: Some(PAWPRINT),
        };
    }
    let (background, ink) = colors(name);
    InlineIcon {
        glyph: code(name).map_or((Cow::Borrowed(name), None), |glyph| {
            (Cow::Owned(glyph.to_string()), Some(Font::Symbols))
        }),
        background,
        ink,
        other: None,
        art: None,
    }
}

/// The Phyrexian symbol of the color with this letter.
fn phyrexian(color: &str) -> &'static str {
    match color {
        "W" => "W/P",
        "U" => "U/P",
        "B" => "B/P",
        "R" => "R/P",
        "G" => "G/P",
        _ => "H",
    }
}

/// The Mana font's character for `symbol`, if the font supplies a glyph. A Phyrexian symbol
/// ("H", or "B/P" of a color) is the font's Phyrexian glyph, as its `ms-p` class draws it.
#[must_use]
fn code(symbol: &str) -> Option<char> {
    let point = match symbol {
        "H" | "W/P" | "U/P" | "B/P" | "R/P" | "G/P" => 0xe618,
        "type:Artifact" => 0xe61e,
        "type:Battle" => 0xe9d1,
        "type:Creature" => 0xe61f,
        "type:Enchantment" => 0xe620,
        "type:Instant" => 0xe621,
        "type:Kindred" => 0xe925,
        "type:Land" => 0xe622,
        "type:Planeswalker" => 0xe623,
        "type:Sorcery" => 0xe624,
        "W" => 0xe600,
        "U" => 0xe601,
        "B" => 0xe602,
        "R" => 0xe603,
        "G" => 0xe604,
        "C" => 0xe904,
        "X" => 0xe615,
        "S" => 0xe619,
        "T" => 0xe61a,
        "Q" => 0xe61b,
        "E" => 0xe907,
        "TK" => 0xe9c4,
        number => 0xe605 + number.parse::<u32>().ok().filter(|&n| n < 16)?,
    };
    char::from_u32(point)
}

/// The disc's color and the glyph's ink for `symbol`: one of the five colors, colorless or snow, or
/// the generic color for a number or any other symbol, as `ManaSymbol` picks its class.
#[must_use]
fn colors(symbol: &str) -> ([u8; 4], [u8; 4]) {
    // A Phyrexian symbol of a color is on that color's disc.
    match symbol.strip_suffix("/P").unwrap_or(symbol) {
        "W" => (symbol::W, symbol::INK),
        "U" => (symbol::U, symbol::U_INK),
        "B" => (symbol::B, symbol::INK),
        "R" => (symbol::R, symbol::INK),
        "G" => (symbol::G, symbol::INK),
        "C" => (symbol::C, symbol::INK),
        "S" => (symbol::S, symbol::S_INK),
        _ => (symbol::GENERIC, symbol::INK),
    }
}

#[cfg(test)]
mod tests {
    use super::{PAWPRINT, code, icon};

    /// {P} was a Phyrexian symbol on a gray disc, as {B/P} is on a black one.
    #[test]
    fn a_pawprint_is_an_icon_and_a_phyrexian_symbol_is_not() {
        assert_eq!(icon("P").art, Some(PAWPRINT));
        assert_eq!(icon("B/P").art, None);
        assert_eq!(code("P"), None);
    }

    /// {R/G/P} is a red and a green Phyrexian symbol, one beside the other.
    #[test]
    fn a_hybrid_phyrexian_symbol_shows_both_its_colors() {
        let both = icon("R/G/P");
        let second = both.other.as_deref().expect("a second half");
        assert_eq!(both.glyph, icon("R/P").glyph);
        assert_eq!(second.glyph, icon("G/P").glyph);
        assert_eq!(both.background, icon("R").background);
        assert_eq!(second.background, icon("G").background);
    }

    /// {C/W} is the colorless symbol beside the white one.
    #[test]
    fn a_colorless_hybrid_symbol_shows_both_its_halves() {
        let both = icon("C/W");
        let second = both.other.as_deref().expect("a second half");
        assert_eq!(both.glyph, icon("C").glyph);
        assert_eq!(both.background, icon("C").background);
        assert_eq!(second.glyph, icon("W").glyph);
        assert_eq!(second.background, icon("W").background);
    }

    /// {S} was the same gray disc as {1}.
    #[test]
    fn a_snow_symbol_has_colors_of_its_own() {
        let snow = icon("S");
        for other in ["W", "U", "B", "R", "G", "C", "1"] {
            assert_ne!(snow.background, icon(other).background, "{other}");
            assert_ne!(snow.ink, icon(other).ink, "{other}");
        }
    }

    #[test]
    fn card_type_icons_have_their_own_names() {
        assert_eq!(code("type:Instant"), Some('\u{e621}'));
        assert_eq!(code("type:Kindred"), Some('\u{e925}'));
        assert_eq!(code("type:W"), None);
    }

    #[test]
    fn numbers_up_to_fifteen_have_glyphs() {
        assert_eq!(code("0"), Some('\u{e605}'));
        assert_eq!(code("15"), Some('\u{e614}'));
        assert_eq!(code("16"), None);
        assert_eq!(code("W/U"), None);
        assert_eq!(code("B/P"), Some('\u{e618}'));
        assert_eq!(code("H"), Some('\u{e618}'));
    }
}
