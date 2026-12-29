// Generated from the card store by `just card header`: notes go below the end marker.
//! Giantfall {1}{R}
//! Instant
//!
//! Choose one —
//! • Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Giantfall
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::ONE,
        &[
            Mode::new(
                &damage_from(
                    target(),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(target()),
                ),
                &[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ),
                ],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
