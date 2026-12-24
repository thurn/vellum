//! The words for lists, colors and kinds of mana that both the vocabulary's own descriptions
//! ([`RuleChange::words`](crate::RuleChange::words)) and the rules text in `vellum_card_text` use.

use crate::characteristics::Colors;
use crate::mana::ManaColor;

/// Items joined as a list: "a", "a or b", "a, b, or c".
pub fn list(items: &[String], conjunction: &str) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} {conjunction} {second}"),
        [init @ .., last] => format!("{}, {conjunction} {last}", init.join(", ")),
    }
}

/// The colors of a set, in lower case: "white", "blue"
/// ([CR 105.1](https://yawgatog.com/resources/magic-rules/#R1051)).
pub fn colors(colors: Colors) -> Vec<String> {
    named(colors, Colors::NAMED, Colors::contains)
}

/// A kind of mana, in lower case: "red", "colorless".
pub const fn mana_color(color: ManaColor) -> &'static str {
    match color {
        ManaColor::White => "white",
        ManaColor::Blue => "blue",
        ManaColor::Black => "black",
        ManaColor::Red => "red",
        ManaColor::Green => "green",
        ManaColor::Colorless => "colorless",
    }
}

/// The wording of one or more hexproof abilities with color qualities (CR 702.11f).
pub fn hexproof_from(set: Colors) -> String {
    let from: Vec<_> = colors(set)
        .into_iter()
        .map(|color| format!("from {color}"))
        .collect();
    format!("hexproof {}", list(&from, "and"))
}

/// The names of the members of a set, in the order the set's list writes them.
pub fn named<T: Copy>(set: T, all: &[(T, &str)], has: impl Fn(T, T) -> bool) -> Vec<String> {
    all.iter()
        .filter(|&&(member, _)| has(set, member))
        .map(|&(_, name)| words_of(name))
        .collect()
}

/// A constant's name as words: `FIRST_STRIKE` is "first strike".
pub fn words_of(constant: &str) -> String {
    constant.to_lowercase().replace('_', " ")
}
