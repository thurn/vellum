// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Archon {6}{W}{W}{W}
//! Creature — Archon, 5/6
//!
//! Flying
//! Creatures can't attack you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingArchon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackYou(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        }),
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
