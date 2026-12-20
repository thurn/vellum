// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger en-Vec {1}{G}{W}
//! Creature — Human Soldier Archer Ranger, 2/2
//!
//! First strike
//! {G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 3c5a9e2fd58b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangerEnVec
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
