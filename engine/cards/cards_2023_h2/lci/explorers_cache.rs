// Generated from the card store by `just card header`: notes go below the end marker.
//! Explorer's Cache {1}{G}
//! Artifact
//!
//! This artifact enters with two +1/+1 counters on it.
//! Whenever a creature you control with a +1/+1 counter on it dies, put a +1/+1 counter on this
//! artifact.
//! {T}: Move a +1/+1 counter from this artifact onto target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_COUNTERED_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::ExplorersCache
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&YOUR_COUNTERED_CREATURE_DIES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&move_counter(CounterKind::PlusOne, this(), target())),
    ])
    .card();
