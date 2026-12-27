// Generated from the card store by `just card header`: notes go below the end marker.
//! Linvala, Keeper of Silence {2}{W}{W}
//! Legendary Creature — Angel, 3/4
//!
//! Flying
//! Activated abilities of creatures your opponents control can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LinvalaKeeperOfSilence
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::ActivateAbilities {
            sources: AbilitySources::Matching(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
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
