// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcage Fiend {1}{B}{B}
//! Creature — Demon, 3/2
//!
//! When this creature dies, each player loses 3 life.
// End of the generated card header.
// Phase draft 0aeae69dc952: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulcageFiend
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_player(), 3))])
    .card();
