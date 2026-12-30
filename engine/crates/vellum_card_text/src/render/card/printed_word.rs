//! The flavor word or ability word a card prints before an ability, or before a later paragraph
//! of one ([`WordPlace`]).

use super::anchors::anchored;
use crate::ability::Designation;
use crate::definition::{Face, FlavorWord, WordPlace};

/// The paragraph `text` of the face's ability at `index`, after its flavor word if it has one
/// (see CR 207.2d), as Tonberry's "Chef's Knife — During your turn, ...". A chapter ability's
/// word follows its chapter symbols: "I, II — Heavenly Strike — Tap ...". A word of a later
/// sentence starts a paragraph there: "Draw two cards.\nLandfall — If ...".
pub(super) fn with_flavor_word(face: &Face, index: usize, text: String) -> String {
    let words = || {
        (face.flavor_words.iter())
            .filter(|f| f.ability.index() == index && f.place != WordPlace::Cost)
    };
    let text = words().fold(text, with_later_word);
    match words().find(|f| f.place == WordPlace::Opening) {
        // "• Sultai — Whenever ...": the anchor word its ability belongs to (see CR 614.12c).
        None if let Designation::Anchor(word) = face.abilities[index].designation() => {
            format!("• {}", anchored(face, word, &text))
        }
        Some(flavor) => match text.split_once(" — ") {
            Some((symbols, body)) if face.abilities[index].chapter_numbers().is_some() => {
                format!("{symbols} — {} — {body}", flavor.word)
            }
            _ => format!("{} — {text}", flavor.word),
        },
        None => text,
    }
}

/// The paragraph `line` of the face's casting option at `index`, after its flavor word if it has one
/// ([`WordPlace::Cost`]).
pub(super) fn with_cost_word(face: &Face, index: usize, line: String) -> String {
    let word = (face.flavor_words.iter())
        .find(|f| f.place == WordPlace::Cost && f.ability.index() == index);
    match word {
        Some(flavor) => format!("{} — {line}", flavor.word),
        None => line,
    }
}

/// The sentence that follows the one that makes a copy, and belongs to its paragraph.
const NEW_TARGETS: &str = ". You may choose new targets for the copy.";

/// `text` with the word `flavor` on a paragraph of its own before the sentence it begins, when
/// it begins a later sentence than the first.
fn with_later_word(text: String, flavor: &FlavorWord) -> String {
    let sentence = match flavor.place {
        WordPlace::Opening | WordPlace::Cost => return text,
        // "You may choose new targets for the copy" goes on from the sentence that copies.
        WordPlace::Last => {
            let body = text.strip_suffix(NEW_TARGETS).unwrap_or(&text);
            // "If you do, discard a card" goes on from the instruction it depends on.
            let body = (body.rfind(". If you do, ")).map_or(body, |at| &body[..at]);
            body.rfind(". ")
        }
        WordPlace::Instead { .. } => (text.find(" instead")).and_then(|at| text[..at].rfind(". ")),
    };
    match sentence {
        Some(stop) if !flavor.word.is_empty() => {
            format!(
                "{}\n{} — {}",
                &text[..=stop],
                flavor.word,
                &text[stop + 2..]
            )
        }
        _ => text,
    }
}
