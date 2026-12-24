// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Buggy {1}{R}
//! Creature — Goblin, 2/2
//!
//! Haste
//! Echo {1}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 759fa084072e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWarBuggy
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::echo(mana("{1}{R}"))])
    .card();
