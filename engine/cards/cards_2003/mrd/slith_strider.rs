// Generated from the card store by `just card header`: notes go below the end marker.
//! Slith Strider {1}{U}{U}
//! Creature — Slith, 1/1
//!
//! Whenever this creature becomes blocked, draw a card.
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft e7857aa332f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlithStrider
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
