// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Fortunes {4}
//! Artifact
//!
//! {8}, {T}: Draw four cards.
// End of the generated card header.
// Phase draft bd18d4173f2c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfFortunes
    .abilities(&[
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP])).effect(&draw(you(), 4))
    ])
    .card();
