// Generated from the card store by `just card header`: notes go below the end marker.
//! Dueling Coach {3}{W}
//! Creature — Human Monk, 2/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! {4}{W}, {T}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
// End of the generated card header.
// Phase draft ace0abb7eb45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelingCoach
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{4}{W}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
