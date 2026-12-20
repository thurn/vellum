// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskfang Mentor {2}{B}
//! Creature — Human Cleric, 1/3
//!
//! When this creature enters, put a lifelink counter on target non-Human creature you control.
//! {1}{B}, {T}: Put a +1/+1 counter on each creature you control with lifelink.
// End of the generated card header.
// Phase draft bf788f04971d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskfangMentor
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
            .effect(&add_counters(target(), CounterKind::Lifelink, 1)),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::LIFELINK),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
