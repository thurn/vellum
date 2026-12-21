// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattered Drake {4}{U}
//! Creature — Zombie Drake, 2/2
//!
//! Flying
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft fc68f67ad290: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TatteredDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
