// Generated from the card store by `just card header`: notes go below the end marker.
//! Mocking Sprite {2}{U}
//! Creature — Faerie Rogue, 2/1
//!
//! Flying
//! Instant and sorcery spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MockingSprite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        SpellCost::Less(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
