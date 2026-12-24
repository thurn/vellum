// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyseer's Chariot {1}{W}
//! Artifact — Vehicle, 3/3
//!
//! Flying
//! As this Vehicle enters, choose a nonland card name.
//! Activated abilities of sources with the chosen name cost {2} more to activate.
//! Crew 2
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyseersChariot
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
        Ability::crew(2),
    ])
    .card();
