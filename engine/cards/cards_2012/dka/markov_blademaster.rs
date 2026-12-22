// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Blademaster {1}{R}{R}
//! Creature — Vampire Warrior, 1/1
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft 2d1f031b3a50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovBlademaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
