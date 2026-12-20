// Generated from the card store by `just card header`: notes go below the end marker.
//! Pewter Golem {5}
//! Artifact Creature — Golem, 4/2
//!
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft f70d90238e9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PewterGolem
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
