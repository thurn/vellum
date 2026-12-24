// Generated from the card store by `just card header`: notes go below the end marker.
//! Meltdown {X}{R}
//! Sorcery
//!
//! Destroy each artifact with mana value X or less.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Meltdown
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        mana_value_at_most_x(),
    ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
