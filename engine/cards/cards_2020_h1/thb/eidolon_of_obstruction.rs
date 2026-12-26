// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Obstruction {1}{W}
//! Enchantment Creature — Spirit, 2/1
//!
//! First strike
//! Loyalty abilities of planeswalkers your opponents control cost {1} more to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfObstruction
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::EachPlayer,
        AbilityCost {
            sources: AbilitySources::Matching(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::EachOpponent),
            ])),
            mana_abilities: false,
            less: 0,
            min_mana: 0,
            more: 1,
            only: CostedAbilities::Loyalty,
            targeting: None,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EIDOLON: &str = Card::EidolonOfObstruction;
    const JACE: &str = Card::JaceBeleren;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opponent's loyalty ability costs one more mana under Eidolon")
            .interaction(&[JACE])
            .battlefield(P0, &[JACE, ISLAND])
            .battlefield(P1, &[EIDOLON])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(JACE, 0),
                Resolve,
                ME.tapped(ISLAND, 1),
                ME.has_loyalty(JACE, 5),
            ]),
        Scenario::new("Eidolon of Obstruction leaves its controller's loyalty abilities alone")
            .interaction(&[JACE])
            .battlefield(P0, &[JACE, ISLAND, EIDOLON])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(JACE, 0),
                Resolve,
                ME.tapped(ISLAND, 0),
                ME.has_loyalty(JACE, 5),
            ]),
    ];
}
