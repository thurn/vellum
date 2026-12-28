//! Neighbours of the filters that name a color.

use vellum_card::words::{ColorWords, Words};
use vellum_card::{Colors, Filter};

use super::super::Neighbours;

/// Another color in place of those `words` names.
pub(super) fn color_parts(words: ColorWords) -> Neighbours<Filter> {
    let other = another_color(words);
    vec![(
        format!("filter colors {:?}", other.read(&Words::NONE)),
        Filter::ColorWords(other),
    )]
}

/// A mana symbol of another color in the mana cost.
pub(super) fn symbol_parts(words: ColorWords) -> Neighbours<Filter> {
    let other = another_color(words);
    vec![(
        format!("mana symbols {:?}", other.read(&Words::NONE)),
        Filter::ManaCostHasColor(other),
    )]
}

/// The first color that `words` doesn't name.
fn another_color(words: ColorWords) -> ColorWords {
    let current = words.read(&Words::NONE);
    let other = (Colors::EACH.into_iter()).find(|&color| !current.contains(color));
    ColorWords::new(other.unwrap_or(Colors::WHITE))
}
