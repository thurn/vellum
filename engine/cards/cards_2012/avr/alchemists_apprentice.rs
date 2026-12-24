// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Apprentice {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread c8394fb56472, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsApprentice
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&draw(you(), 1))],
    )
    .card();
