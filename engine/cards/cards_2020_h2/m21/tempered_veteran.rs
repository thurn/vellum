// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempered Veteran {1}{W}
//! Creature — Human Knight, 1/2
//!
//! {W}, {T}: Put a +1/+1 counter on target creature with a +1/+1 counter on it.
//! {4}{W}{W}, {T}: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft d0d4f512baf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemperedVeteran
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{4}{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
