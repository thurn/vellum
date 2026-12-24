// Generated from the card store by `just card header`: notes go below the end marker.
//! Furyborn Hellkite {4}{R}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Bloodthirst 6 (If an opponent was dealt damage this turn, this creature enters with six +1/+1
//! counters on it.)
//! Flying
// End of the generated card header.
// Provisional (unread 1cfdb6a7c6fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurybornHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::bloodthirst(6)])
    .card();
