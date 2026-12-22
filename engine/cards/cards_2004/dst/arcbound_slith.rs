// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Slith {2}
//! Artifact Creature — Slith, 0/0
//!
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
//! Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1
//! counters on target artifact creature.)
// End of the generated card header.
// Phase draft 61b60f14e625: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundSlith
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::modular(1),
        Ability::modular_dies(),
    ])
    .card();
