//! The chapter abilities of a Saga that one chapter number triggers (see CR 715.2b).

use super::render_ability_of;
use crate::definition::{CardDef, FaceIx};
use crate::render::designations::roman;

/// What a Saga with `face` of `def` does on chapter `number`: each chapter ability with that
/// number, after its symbol alone, as "II — Draw a card." for a card's "I, II — Draw a card." A
/// number with no ability is its symbol.
pub fn render_chapter(def: &CardDef, face: FaceIx, number: u8) -> String {
    let symbol = roman(number);
    let texts: Vec<String> = def
        .face(face)
        .abilities
        .iter()
        .filter(|ability| {
            ability
                .chapter_numbers()
                .is_some_and(|(first, last)| (first..=last).contains(&number))
        })
        .map(|ability| {
            let text = render_ability_of(def, face, ability);
            match text.split_once(" — ") {
                Some((_, does)) => format!("{symbol} — {does}"),
                None => text,
            }
        })
        .collect();
    if texts.is_empty() {
        symbol
    } else {
        texts.join("\n")
    }
}
