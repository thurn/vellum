// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Blademaster {1}{R}{R}
//! Creature — Vampire Warrior, 1/1
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 2d1f031b3a50, rulings, ui): `just set debt` says what is left to settle.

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
