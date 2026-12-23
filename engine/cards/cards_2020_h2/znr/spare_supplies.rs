// Generated from the card store by `just card header`: notes go below the end marker.
//! Spare Supplies {2}
//! Artifact
//!
//! This artifact enters tapped.
//! When this artifact enters, draw a card.
//! {2}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 4d8135ee9265: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpareSupplies
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
