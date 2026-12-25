// Generated from the card store by `just card header`: notes go below the end marker.
//! Writhing Necromass {6}{B}
//! Creature — Zombie Giant, 5/5
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
//! Deathtouch
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrithingNecromass
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        ))),
    ))
    .on_the_stack()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
