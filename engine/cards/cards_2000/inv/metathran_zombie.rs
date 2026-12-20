// Generated from the card store by `just card header`: notes go below the end marker.
//! Metathran Zombie {1}{U}
//! Creature — Metathran Zombie, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft a8f4d1faa32e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetathranZombie
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
