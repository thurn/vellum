// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Summons {3}{G}{G}
//! Instant
//!
//! Search your library for up to two creature cards with different names, reveal them, put them
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharedSummons
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Types(Types::CREATURE),
        count: Amount::Fixed(2),
        found: Found::DifferentNamesRevealToHand,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
