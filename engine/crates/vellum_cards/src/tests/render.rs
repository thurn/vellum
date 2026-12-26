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

/// A change to a loyalty cost can include a symbol such as `[+1]` in the rules text.
/// Check the text after each opening bracket so a symbol cannot hide another placeholder.
fn starts_loyalty_symbol(rest: &str) -> bool {
    let Some((symbol, _)) = rest.split_once(']') else {
        return false;
    };
    if symbol == "0" {
        return true;
    }
    let Some(amount) = symbol.strip_prefix(['+', '-', '\u{2212}']) else {
        return false;
    };
    amount == "X" || (!amount.is_empty() && amount.bytes().all(|b| b.is_ascii_digit()))
}

/// Every face must render without empty lines or unresolved placeholders. On most faces
/// only loyalty symbols use square brackets. Cleave also brackets the words it removes,
/// so on those faces we check for the known placeholders in `PLACEHOLDERS`.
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
                text.split('[')
                    .skip(1)
                    .any(|rest| !starts_loyalty_symbol(rest))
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
