// Generated from the card store by `just card header`: notes go below the end marker.
//! Nazgûl {2}{B}
//! Creature — Wraith Knight, 1/2
//!
//! Deathtouch
//! When this creature enters, the Ring tempts you.
//! Whenever the Ring tempts you, put a +1/+1 counter on each Wraith you control.
//! A deck can have up to nine cards named Nazgûl.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nazgul
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        when_enters(&ring_tempts(you())),
        Ability::triggered(&Trigger::ring_tempts(Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Wraith),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::up_to_in_deck(9),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
