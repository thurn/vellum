// Generated from the card store by `just card header`: notes go below the end marker.
//! Clarion Conqueror {2}{W}
//! Creature — Dragon, 3/3
//!
//! Flying
//! Activated abilities of artifacts, creatures, and planeswalkers can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClarionConqueror
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::ActivateAbilities {
            sources: AbilitySources::Matching(Filter::Types(
                Types::ARTIFACT
                    .union(Types::CREATURE)
                    .union(Types::PLANESWALKER),
            )),
            mana_abilities: true,
        },
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
