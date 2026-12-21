// Generated from the card store by `just card header`: notes go below the end marker.
//! Candy Trail {1}
//! Artifact — Food Clue
//!
//! When this artifact enters, scry 2.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life and draw a card.
// End of the generated card header.
// Phase draft 310767ffd391: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CandyTrail
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
    ])
    .card();
