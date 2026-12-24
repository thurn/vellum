// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Snare {2}{W}
//! Artifact
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this artifact enters, exile target nonland permanent an opponent controls until this
//! artifact leaves the battlefield.
//! Max speed — {T}: Put a +1/+1 counter on target creature or Vehicle you control. Activate only as
//! a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousSnare
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::max_speed(
            Ability::activated(Cost::of_parts(&[CostPart::TAP]))
                .as_a_sorcery()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Vehicle),
                        ]),
                        Filter::Whose(&Players::You),
                    ]),
                ))
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
