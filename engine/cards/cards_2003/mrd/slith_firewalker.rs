// Generated from the card store by `just card header`: notes go below the end marker.
//! Slith Firewalker {R}{R}
//! Creature — Slith, 1/1
//!
//! Haste
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft e00d0a2c45d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlithFirewalker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
