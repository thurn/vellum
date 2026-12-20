// Generated from the card store by `just card header`: notes go below the end marker.
//! Clay Statue {4}
//! Artifact Creature — Golem, 3/1
//!
//! {2}: Regenerate this creature.
// End of the generated card header.
// Phase draft 25b83a6d7e7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClayStatue
    .abilities(&[Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this()))])
    .card();
