// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Troll {2}{G}{G}
//! Creature — Troll Giant, 3/3
//!
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft e6edfbfab46d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
