// Generated from the card store by `just card header`: notes go below the end marker.
//! Defend the Hearth {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt to players this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefendTheHearth
    .abilities(&[Ability::spell().effect(&prevent_combat_to_players())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
