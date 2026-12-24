// Generated from the card store by `just card header`: notes go below the end marker.
//! Spare Supplies {2}
//! Artifact
//!
//! This artifact enters tapped.
//! When this artifact enters, draw a card.
//! {2}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 4d8135ee9265, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpareSupplies
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
