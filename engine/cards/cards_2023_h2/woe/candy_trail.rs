// Generated from the card store by `just card header`: notes go below the end marker.
//! Candy Trail {1}
//! Artifact — Food Clue
//!
//! When this artifact enters, scry 2.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card.
// End of the generated card header.
// Provisional (unread 310767ffd391, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CandyTrail
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
    ])
    .card();
