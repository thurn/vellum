// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladegraft Aspirant {2}{R}
//! Creature — Phyrexian Warrior, 2/3
//!
//! Menace
//! Equipment spells you cast cost {1} less to cast.
//! Activated abilities of Equipment you control that target this creature cost {1} less to
//! activate.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladegraftAspirant
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Equipment),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ])),
                mana_abilities: true,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: Some(&Filter::OneOf(&Objects::This)),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
