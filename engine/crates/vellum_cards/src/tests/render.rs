//! Every card renders to rules text.

use vellum_card::{CastingOption, RewritingKeyword};

use crate::CARDS;

/// Placeholder strings emitted by `vellum_card::render` when a face uses a Rust body or
/// references an ability or meld partner that could not be found.
const PLACEHOLDERS: &[&str] = &[
    "[custom ability]",
    "[an ability]",
    "[granted ability]",
    "[delayed ability]",
    "[reflexive ability]",
    "[its meld partner]",
    "[its meld result]",
    "[unsupported ",
];

/// Every card, written in a file or complete from the card store, renders each face without
/// a panic, with a line for each paragraph and no placeholder: no card's ability is a Rust
/// body, and each delayed or granted ability is found on its face. Cleave faces legitimately
/// put removed words in square brackets, so they are checked against `PLACEHOLDERS` rather
/// than rejecting every `[`. How closely the text matches Oracle's is measured elsewhere,
/// against Scryfall.
#[test]
fn every_card_renders_to_rules_text() {
    for def in CARDS.cards().iter().chain(CARDS.from_store()) {
        for face in def.printed_face_ixs() {
            let text = vellum_card::render::render_face(def, face);
            let has_cleave = def.face(face).casting.iter().any(|option| {
                matches!(
                    option,
                    CastingOption::Rewritten {
                        keyword: RewritingKeyword::Cleave,
                        ..
                    }
                )
            });
            let has_placeholder = if has_cleave {
                PLACEHOLDERS
                    .iter()
                    .any(|placeholder| text.contains(placeholder))
            } else {
                text.contains('[')
            };
            assert!(
                !has_placeholder && !text.lines().any(str::is_empty),
                "{}: {text}",
                def.face_name(face)
            );
        }
    }
}

/// A range from one to two targets doesn't allow zero, and the targets said again are the
/// subject of their sentence.
#[test]
fn a_range_of_one_or_two_targets_renders_as_oracle_says_it() {
    let text = CARDS
        .cards()
        .iter()
        .flat_map(|def| def.printed_face_ixs().map(move |face| (def, face)))
        .find(|&(def, face)| def.face_name(face) == "Fancy Footwork")
        .map(|(def, face)| vellum_card::render::render_face(def, face));
    let text = text.expect("Fancy Footwork is implemented");
    assert!(
        text.contains("Untap one or two target creatures. They each get +2/+2"),
        "{text}"
    );
}
