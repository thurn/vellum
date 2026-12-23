// Generated from the card store by `just card header`: notes go below the end marker.
//! Drill Too Deep {1}{R}
//! Instant
//!
//! Choose one —
//! • Put five charge counters on target Spacecraft or Planet you control.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrillTooDeep
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &add_counters(target(), CounterKind::Charge, 5),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Spacecraft),
                    Filter::Subtype(Subtype::Planet),
                ]),
                yours(),
            ]))],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        ),
    ]))])
    .card();
