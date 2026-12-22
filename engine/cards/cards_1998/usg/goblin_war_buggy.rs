// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Buggy {1}{R}
//! Creature — Goblin, 2/2
//!
//! Haste
//! Echo {1}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 759fa084072e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWarBuggy
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::echo(mana("{1}{R}"))])
    .card();
