// Generated from the card store by `just card header`: notes go below the end marker.
//! Doc Aurlock, Grizzled Genius {G}{U}
//! Legendary Creature — Bear Druid, 2/3
//!
//! Spells you cast from your graveyard or from exile cost {2} less to cast.
//! Plotting cards from your hand costs {2} less.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DocAurlockGrizzledGenius
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[Filter::InZone(Zone::Graveyard), Filter::InZone(Zone::Exile)]),
            SpellCost::Less(2),
        )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Plot,
                targeting: None,
            },
        )),
    ])
    .card();
