// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Predicament {4}{B}
//! Instant
//!
//! Each opponent sacrifices an artifact creature and a nonartifact creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousPredicament
    .abilities(&[Ability::spell().effect(&sacrifice_by_filters(
        each_opponent(),
        &[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
