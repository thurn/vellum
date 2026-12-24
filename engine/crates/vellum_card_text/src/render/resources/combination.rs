use crate::mana::ManaColor;
use crate::render::words::{list, number, symbol};

/// Oracle lists the choices when there are at most three. Two kinds of mana
/// have one choice for each possible count of the first kind, from zero to
/// `amount`. Three or more kinds already give six choices at two mana.
///
/// The phrase "of colors" covers all five colors in [CR 106.1a]:
/// "There are five colors of mana: white, blue, black, red, and green."
///
/// [CR 106.1a]: https://yawgatog.com/resources/magic-rules/#R1061a
pub(super) fn phrase(amount: u8, kinds: &[ManaColor]) -> Option<String> {
    if amount < 2 || kinds.len() < 2 || (amount == 2 && kinds.len() == 2) {
        return None;
    }
    Some(format!(
        "{} mana in any combination of {}",
        number(amount),
        choices(kinds)
    ))
}

/// The kinds a combination may have: "{U} and/or {R}", or "colors" for all five.
pub(super) fn choices(kinds: &[ManaColor]) -> String {
    if kinds.len() == 5 && !kinds.contains(&ManaColor::Colorless) {
        "colors".to_owned()
    } else {
        let symbols: Vec<_> = kinds.iter().map(|&kind| symbol(kind).to_owned()).collect();
        list(&symbols, "and/or")
    }
}
