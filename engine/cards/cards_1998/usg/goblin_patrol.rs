// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Patrol {R}
//! Creature — Goblin, 2/1
//!
//! Echo {R} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 68c01171aba4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinPatrol
    .abilities(&[Ability::echo(mana("{R}"))])
    .card();
