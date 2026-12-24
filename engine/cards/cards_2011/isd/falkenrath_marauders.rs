// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Marauders {3}{R}{R}
//! Creature — Vampire Warrior, 2/2
//!
//! Flying
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Whenever this creature deals combat damage to a player, put two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 17f78c1bca20, rulings, ui): `just set debt` says what is left to settle.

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
