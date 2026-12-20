// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Wall {4}
//! Artifact Creature — Wall, 0/6
//!
//! Defender (This creature can't attack.)
//! {1}: Regenerate this creature.
// End of the generated card header.
// Phase draft 93c7e71170e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}"))).effect(&regenerate(this()))])
    .card();
