// Generated from the card store by `just card header`: notes go below the end marker.
//! Morgue Thrull {2}{B}
//! Creature — Thrull, 2/2
//!
//! Sacrifice this creature: Mill three cards.
// End of the generated card header.
// Phase draft 27a51e36873b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorgueThrull
    .abilities(
        &[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&mill(you(), 3))],
    )
    .card();
