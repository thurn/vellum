// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanglesap {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn by creatures without trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tanglesap
    .abilities(&[Ability::spell().effect(&prevent_all_combat_damage(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::TRAMPLE)),
        ])),
        PreventSide::By,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
