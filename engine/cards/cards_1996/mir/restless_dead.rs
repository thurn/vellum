// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Dead {1}{B}
//! Creature — Skeleton, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft b5ceb330e7e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessDead
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
