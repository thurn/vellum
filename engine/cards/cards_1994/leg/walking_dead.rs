// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Dead {1}{B}
//! Creature — Zombie, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 530600f7772a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkingDead
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
