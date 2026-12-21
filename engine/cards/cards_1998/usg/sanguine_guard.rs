// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Guard {1}{B}{B}
//! Creature — Phyrexian Zombie Knight, 2/2
//!
//! First strike
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 5d0c90de699f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguineGuard
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
