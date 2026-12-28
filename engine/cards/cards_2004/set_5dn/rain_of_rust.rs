// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Rust {3}{R}{R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target land.
//! Entwine {3}{R} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfRust
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        ),
        Mode::new(&destroy(target()), &[TargetSpec::permanent(land())]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
