// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Patrol {R}
//! Creature — Goblin, 2/1
//!
//! Echo {R} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 68c01171aba4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinPatrol
    .abilities(&[Ability::echo(mana("{R}"))])
    .card();
