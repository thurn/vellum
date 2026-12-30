//! Facts read from printed card records.

pub mod deck_colors;

/// Reads the words before the long dash, where the card types and supertypes
/// appear. [CR 205.4a] says that “A card’s supertypes are printed directly
/// before its card types.”
///
/// [CR 205.4a]: https://yawgatog.com/resources/magic-rules/#R2054a
fn types(type_line: &str) -> impl Iterator<Item = &str> {
    type_line
        .split('—')
        .next()
        .unwrap_or_default()
        .split_whitespace()
}

/// Whether `type_line` has the supertype Legendary.
pub fn is_legendary_type_line(type_line: &str) -> bool {
    types(type_line).any(|word| word == "Legendary")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legendary_is_read_only_from_the_supertypes_before_the_dash() {
        assert!(is_legendary_type_line("Legendary Planeswalker — Jace"));
        assert!(!is_legendary_type_line("Creature — Dryad"));
        assert!(!is_legendary_type_line("Creature — Legendary"));
    }
}
