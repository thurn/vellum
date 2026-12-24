// Generated from the card store by `just card header`: notes go below the end marker.
//! High Fae Trickster {3}{U}
//! Creature — Faerie Wizard, 4/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! You may cast spells as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighFaeTrickster
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Any),
        when: When::AsInstant,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
