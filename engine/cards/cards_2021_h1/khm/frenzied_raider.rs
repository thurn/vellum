// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Raider {1}{R}
//! Creature — Demon Berserker, 2/2
//!
//! Whenever you activate a boast ability, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedRaider
    .abilities(
        &[
            Ability::triggered(&Trigger::activates_boast(Players::You)).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
