// Generated from the card store by `just card header`: notes go below the end marker.
//! Keensight Mentor {2}{W}
//! Creature — Human Cleric, 1/4
//!
//! When this creature enters, put a vigilance counter on target non-Human creature you control.
//! {1}{W}, {T}: Put a +1/+1 counter on each creature you control with vigilance.
// End of the generated card header.
// Phase draft 4f12e434f004: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeensightMentor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Vigilance, 1)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::VIGILANCE),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
