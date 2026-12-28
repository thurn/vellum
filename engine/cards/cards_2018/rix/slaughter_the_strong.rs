// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter the Strong {1}{W}{W}
//! Sorcery
//!
//! Each player chooses any number of creatures they control with total power 4 or less, then
//! sacrifices all other creatures they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaughterTheStrong
    .abilities(
        &[Ability::spell().effect(&Effect::Keep(KeepEffect::ByPower {
            players: Players::EachPlayer,
            among: creature(),
            limit: 4,
        }))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
