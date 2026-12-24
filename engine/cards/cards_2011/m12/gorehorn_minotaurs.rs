// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorehorn Minotaurs {2}{R}{R}
//! Creature — Minotaur Warrior, 3/3
//!
//! Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1
//! counters on it.)
// End of the generated card header.
// Provisional (unread ebc24106e77b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorehornMinotaurs
    .abilities(&[Ability::bloodthirst(2)])
    .card();
