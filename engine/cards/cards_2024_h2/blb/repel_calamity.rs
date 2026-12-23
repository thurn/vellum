// Generated from the card store by `just card header`: notes go below the end marker.
//! Repel Calamity {1}{W}
//! Instant
//!
//! Destroy target creature with power or toughness 4 or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepelCalamity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[power_at_least(4), toughness_at_least(4)]),
        ])))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
