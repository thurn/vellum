// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushblade Commander {B}{R}
//! Creature — Azra Warrior, 2/2
//!
//! Warriors your team controls have haste.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushbladeCommander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            your_teams(),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
