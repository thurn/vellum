// Generated from the card store by `just card header`: notes go below the end marker.
//! Exiled Doomsayer {1}{W}
//! Creature — Human Cleric, 1/2
//!
//! All morph costs cost {2} more. (This doesn't affect the cost to cast creature spells face down.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExiledDoomsayer
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::MorphCost(mana("{2}")),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
