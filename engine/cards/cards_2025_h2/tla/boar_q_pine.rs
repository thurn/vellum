// Generated from the card store by `just card header`: notes go below the end marker.
//! Boar-q-pine {2}{R}
//! Creature — Boar Porcupine, 2/2
//!
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread d0c89fd5bedb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoarQPine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
