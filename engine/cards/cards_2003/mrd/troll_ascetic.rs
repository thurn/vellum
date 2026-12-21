// Generated from the card store by `just card header`: notes go below the end marker.
//! Troll Ascetic {1}{G}{G}
//! Creature — Troll Shaman, 3/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 2757944db423: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollAscetic
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
