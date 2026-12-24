// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Shikari {1}{R}{W}
//! Artifact Creature — Cat Soldier, 0/0
//!
//! First strike
//! When this creature enters, put a +1/+1 counter on each other artifact creature you control.
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread 53738695b0c5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundShikari
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
        Ability::modular(2),
        Ability::modular_dies(),
    ])
    .card();
