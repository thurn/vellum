//! Every card renders to rules text.

use vellum_card::{CastingOption, RewritingKeyword};

use crate::CARDS;

/// Placeholder strings emitted by `vellum_card_text` when a face uses a Rust body or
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

/// Whether `rest`, the slice right after `[`, begins with a loyalty cost symbol such as `[+1]`,
/// `[-2]`, `[0]`, or `[+X]`, which Oracle text writes in square brackets.
fn is_loyalty_symbol(rest: &str) -> bool {
    let Some((inside, _)) = rest.split_once(']') else {
        return false;
    };
    if inside == "0" {
        return true;
    }
    let Some(amount) = inside
        .strip_prefix('+')
        .or_else(|| inside.strip_prefix('-'))
    else {
        return false;
    };
    !amount.is_empty() && (amount == "X" || amount.bytes().all(|b| b.is_ascii_digit()))
}

/// Every card, written in a file or complete from the card store, renders each face without
/// a panic, with a line for each paragraph and no placeholder: no card's ability is a Rust
/// body, and each delayed or granted ability is found on its face. Cleave faces legitimately
/// put removed words in square brackets, so they are checked against `PLACEHOLDERS` rather
/// than rejecting every `[`, and loyalty cost symbols such as `[+1]` are allowed on any face.
/// How closely the text matches Oracle's is measured elsewhere, against Scryfall.
#[test]
fn every_card_renders_to_rules_text() {
    for def in CARDS.cards().iter().chain(CARDS.from_store()) {
        for face in def.printed_face_ixs() {
            let text = vellum_card_text::render_face(def, face);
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
                text.match_indices('[')
                    .any(|(i, _)| !is_loyalty_symbol(&text[i + 1..]))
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
        .map(|(def, face)| vellum_card_text::render_face(def, face));
    let text = text.expect("Fancy Footwork is implemented");
    assert!(
        text.contains("Untap one or two target creatures. They each get +2/+2"),
        "{text}"
    );
}
