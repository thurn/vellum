// Generated from the card store by `just card header`: notes go below the end marker.
//! Methods of the Mighty {3}{W}
//! Instant
//!
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target tapped creature.
//! • Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread 384009dcd136, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MethodsOfTheMighty
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 3),
        &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                )],
            ),
            Mode::new(
                &add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
                &[],
            ),
        ],
    ))])
    .card();
