// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinata, Dawn-Crowned {1}{U}{R}{W}
//! Legendary Creature — Kirin Spirit, 4/4
//!
//! Flying, trample
//! Spells you cast cost {1} less to cast for each target.
//! Spells your opponents cast cost {1} more to cast for each target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinataDawnCrowned
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessPerTarget(1),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::MorePerTarget(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
