// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatter Assumptions {1}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • Target opponent reveals their hand and discards all colorless nonland cards.
//! • Target opponent reveals their hand and discards all multicolored cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORLESS_NONLAND: Filter = Filter::All(&[Filter::Colorless, nonland()]);
static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(Zone::Hand, &target_player(), COLORLESS_NONLAND)),
        ]),
        &[TargetSpec::opponent()],
    ),
    Mode::new(
        &sequence(&[
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(Zone::Hand, &target_player(), Filter::Multicolored)),
        ]),
        &[TargetSpec::opponent()],
    ),
]);

pub static CARD: CardDef = Printed::ShatterAssumptions
    .abilities(&[Ability::modal(&MODAL)])
    .card();
