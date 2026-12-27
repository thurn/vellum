// Generated from the card store by `just card header`: notes go below the end marker.
//! Oppressive Rays {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block unless its controller pays {3}.
//! Activated abilities of enchanted creature cost {3} more to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OppressiveRays
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CombatCostOn(Objects::AttachedTo, ManaCost::generic(3)),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 3,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
