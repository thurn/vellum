// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Wall {1}{B}{B}
//! Creature — Wall, 3/2
//!
//! Defender (This creature can't attack.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 503849d9be4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
