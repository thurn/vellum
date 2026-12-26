// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonkin Berserker {1}{R}
//! Creature — Human Berserker, 2/2
//!
//! First strike
//! Boast abilities you activate cost {1} less to activate for each Dragon you control.
//! Boast — {4}{R}: Create a 5/5 red Dragon creature token with flying. (Activate only if this
//! creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragonkin Berserker
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

/// "Boast abilities you activate cost {1} less to activate for each Dragon you control."
const BOASTS_COST_LESS: RuleChange = RuleChange::ability_costs_less_by(
    Players::You,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 0,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::Boast,
        targeting: None,
    },
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        yours(),
    ]))),
);

pub static CARD: CardDef = Printed::DragonkinBerserker
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::rule_change(&BOASTS_COST_LESS),
        Ability::activated(Cost::mana(mana("{4}{R}")))
            .boast()
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
