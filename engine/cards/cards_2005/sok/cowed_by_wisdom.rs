// Generated from the card store by `just card header`: notes go below the end marker.
//! Cowed by Wisdom {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block unless its controller pays {1} for each card in your
//! hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{1} for each card in your hand."
const CARDS_IN_HAND: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef = Printed::CowedByWisdom
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CombatCostOnBy(Objects::AttachedTo, &CARDS_IN_HAND),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
