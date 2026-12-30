// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Stone {5}
//! Artifact
//!
//! If you would lose unspent mana, that mana becomes colorless instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorizonStone
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::unspent_mana_becomes(ManaColor::Colorless)),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
