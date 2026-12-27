// Generated from the card store by `just card header`: notes go below the end marker.
//! Razia's Purification {4}{R}{W}
//! Sorcery
//!
//! Each player chooses three permanents they control, then sacrifices the rest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaziasPurification
    .abilities(&[Ability::spell().effect(&keep_and_sacrifice_rest(
        Players::EachPlayer,
        Filter::Any,
        3,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
