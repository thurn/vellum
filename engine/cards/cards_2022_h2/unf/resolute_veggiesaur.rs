// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Veggiesaur {2}{G}
//! Creature — Dinosaur Employee, 3/3
//!
//! Trample
//! Whenever you roll your third die each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoluteVeggiesaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::rolled_nth_die(Players::You, 3)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
