// Generated from the card store by `just card header`: notes go below the end marker.
//! Metalspinner's Puzzleknot {2}
//! Artifact
//!
//! When this artifact enters, you draw a card and you lose 1 life.
//! {2}{B}, Sacrifice this artifact: You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread e833f77fe78f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetalspinnersPuzzleknot
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[
        Wording::of(0).says_you().joined(&[Join::And]),
        Wording::of(1).says_you().joined(&[Join::And]),
    ])
    .card();
