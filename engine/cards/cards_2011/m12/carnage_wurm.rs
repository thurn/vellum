// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage Wurm {6}{G}
//! Creature — Wurm, 6/6
//!
//! Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1
//! counters on it.)
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
// End of the generated card header.
// Provisional (unread 70e4449477c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnageWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::bloodthirst(3)])
    .card();
