// Generated from the card store by `just card header`: notes go below the end marker.
//! HULK SMASH! {1}{R}
//! Instant
//!
//! Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 4 or more.)
//! Choose one. If this spell was cast using teamwork, choose both instead.
//! • Destroy target noncreature artifact.
//! • Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkSmash
    .abilities(&[Ability::modal(&Modal::both_if_teamwork(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                noncreature(),
            ]))],
        ),
        Mode::new(
            &damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ],
        ),
    ]))])
    .casting(&[CastingOption::Teamwork(4)])
    .card();
