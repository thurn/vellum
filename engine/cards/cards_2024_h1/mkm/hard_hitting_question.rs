// Generated from the card store by `just card header`: notes go below the end marker.
//! Hard-Hitting Question {G}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to target creature or planeswalker
//! you don't control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardHittingQuestion
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ]),
            ),
        ])
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(nth_target(1)),
            Amount::Power(target()),
        ))])
    .card();
