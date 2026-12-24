// Generated from the card store by `just card header`: notes go below the end marker.
//! Dueling Coach {3}{W}
//! Creature — Human Monk, 2/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! {4}{W}, {T}: Put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ace0abb7eb45, rulings, ui): `just set debt` says what is left to settle.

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
