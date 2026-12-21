// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornbash Mentor {2}{G}
//! Creature — Human Warrior, 3/3
//!
//! When this creature enters, put a trample counter on target non-Human creature you control.
//! {2}{G}, {T}: Put a +1/+1 counter on each creature you control with trample.
// End of the generated card header.
// Phase draft f3b3f891ea68: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornbashMentor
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
            .effect(&add_counters(target(), CounterKind::Trample, 1)),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::TRAMPLE),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
