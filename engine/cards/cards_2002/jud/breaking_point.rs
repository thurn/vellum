// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaking Point {1}{R}{R}
//! Sorcery
//!
//! Any player may have Breaking Point deal 6 damage to them. If no one does, destroy all creatures.
//! Creatures destroyed this way can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakingPoint
    .abilities(&[Ability::spell().effect(&first_willing(
        each_player(),
        &deal_damage_to(Players::ThatPlayer, 6),
        &destroy_without_regeneration(permanents(creature())),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
