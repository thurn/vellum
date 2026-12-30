// Generated from the card store by `just card header`: notes go below the end marker.
//! Slash the Ranks {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures and planeswalkers except for commanders.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlashTheRanks
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        Filter::Not(&Filter::Commander),
    ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
