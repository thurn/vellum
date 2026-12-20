// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Apprentice {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft c8394fb56472: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsApprentice
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&draw(you(), 1))],
    )
    .card();
