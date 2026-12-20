// Generated from the card store by `just card header`: notes go below the end marker.
//! Revered Dead {1}{W}
//! Creature — Spirit Soldier, 1/1
//!
//! {W}: Regenerate this creature.
// End of the generated card header.
// Phase draft 77acf5686ffe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReveredDead
    .abilities(&[Ability::activated(Cost::mana(mana("{W}"))).effect(&regenerate(this()))])
    .card();
