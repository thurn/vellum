// Generated from the card store by `just card header`: notes go below the end marker.
//! Frillscare Mentor {2}{R}
//! Creature — Human Warrior, 3/2
//!
//! When this creature enters, put a menace counter on target non-Human creature you control. (It
//! can't be blocked except by two or more creatures.)
//! {2}{R}, {T}: Put a +1/+1 counter on each creature you control with menace.
// End of the generated card header.
// Phase draft f5fc4833ef9c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrillscareMentor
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
            .effect(&add_counters(target(), CounterKind::Menace, 1)),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::MENACE),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
