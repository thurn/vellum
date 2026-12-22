// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromkirk Patrol {4}{B}
//! Creature — Vampire Soldier, 4/3
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft 3707d1c980c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromkirkPatrol
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
