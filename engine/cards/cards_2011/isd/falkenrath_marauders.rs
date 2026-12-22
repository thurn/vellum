// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Marauders {3}{R}{R}
//! Creature — Vampire Warrior, 2/2
//!
//! Flying
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Whenever this creature deals combat damage to a player, put two +1/+1 counters on it.
// End of the generated card header.
// Phase draft 17f78c1bca20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathMarauders
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card();
