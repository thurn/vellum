//! How a decklist writes a card whose colors its player marked ([CR 207.5]): "Cryptic Spires"
//! with white and blue circled is the entry `Cryptic Spires [WU]`.
//!
//! The marks are part of the entry's name, so everything that stores or sends a decklist as
//! counts and names keeps them: a deck, a save, an invitation to a game and a scenario.
//!
//! [CR 207.5]: https://yawgatog.com/resources/magic-rules/#R2075

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use crate::characteristics::Colors;

/// The letter of each color, as [`Colors::EACH`] lists them.
const LETTERS: [char; 5] = ['W', 'U', 'B', 'R', 'G'];

/// One entry of a decklist: a card's name and the colors marked on that copy of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckEntry<'a> {
    pub name: &'a str,
    /// [`Colors::NONE`] for a card with no marks, as almost every card is.
    pub colors: Colors,
}

impl<'a> DeckEntry<'a> {
    /// Reads an entry. Text that ends in anything but distinct color letters in brackets is a
    /// name as it stands, so `Cryptic Spires [WW]` names a card that does not exist.
    pub fn read(entry: &'a str) -> DeckEntry<'a> {
        let plain = DeckEntry {
            name: entry,
            colors: Colors::NONE,
        };
        let Some((name, letters)) = entry
            .strip_suffix(']')
            .and_then(|marked| marked.rsplit_once(" ["))
        else {
            return plain;
        };
        let mut colors = Colors::NONE;
        for letter in letters.chars() {
            let Some(at) = LETTERS.iter().position(|&l| l == letter) else {
                return plain;
            };
            if colors.intersects(Colors::EACH[at]) {
                return plain;
            }
            colors = colors.union(Colors::EACH[at]);
        }
        if colors == Colors::NONE {
            return plain;
        }
        DeckEntry { name, colors }
    }
}

/// The entry for the card `name` with `colors` marked, its letters in the rules' order: `name`
/// itself with none. A program keeps one string for each card and set of colors it asks for.
pub fn marked_entry(name: &'static str, colors: Colors) -> &'static str {
    static ENTRIES: Mutex<BTreeMap<(&'static str, u8), &'static str>> = Mutex::new(BTreeMap::new());
    if colors == Colors::NONE {
        return name;
    }
    let mut entries = ENTRIES.lock().unwrap_or_else(PoisonError::into_inner);
    entries.entry((name, colors.0)).or_insert_with(|| {
        let letters: String = (Colors::EACH.into_iter().zip(LETTERS))
            .filter_map(|(color, letter)| colors.intersects(color).then_some(letter))
            .collect();
        String::leak(format!("{name} [{letters}]"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_reads_back_as_it_was_written() {
        let marks = Colors::BLUE.union(Colors::GREEN);
        let entry = marked_entry("Test Land", marks);
        assert_eq!(entry, "Test Land [UG]");
        let read = DeckEntry::read(entry);
        assert_eq!((read.name, read.colors), ("Test Land", marks));
        assert_eq!(DeckEntry::read("Test Land [GU]"), read);
        assert_eq!(marked_entry("Test Land", Colors::NONE), "Test Land");
    }

    #[test]
    fn marks_that_repeat_or_name_no_color_are_no_marks() {
        for entry in [
            "Test Land",
            "Test Land [WW]",
            "Test Land [X]",
            "Test Land []",
        ] {
            let read = DeckEntry::read(entry);
            assert_eq!((read.name, read.colors), (entry, Colors::NONE));
        }
    }
}
