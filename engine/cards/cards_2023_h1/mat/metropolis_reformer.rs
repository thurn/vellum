// Generated from the card store by `just card header`: notes go below the end marker.
//! Metropolis Reformer {2}{W}
//! Creature — Angel Cleric, 2/3
//!
//! Flying, vigilance
//! You have hexproof.
//! Whenever this creature is dealt damage, you gain that much life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetropolisReformer
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
