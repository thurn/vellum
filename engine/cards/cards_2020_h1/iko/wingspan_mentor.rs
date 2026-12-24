// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingspan Mentor {2}{U}
//! Creature — Human Wizard, 1/3
//!
//! When this creature enters, put a flying counter on target non-Human creature you control.
//! {2}{U}, {T}: Put a +1/+1 counter on each creature you control with flying.
// End of the generated card header.
// Provisional (unread 9b60842337ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingspanMentor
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
            .effect(&add_counters(target(), CounterKind::Flying, 1)),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
