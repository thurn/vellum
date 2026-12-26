// Generated from the card store by `just card header`: notes go below the end marker.
//! Tithe Taker {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! During your turn, spells your opponents cast cost {1} more to cast and abilities your opponents
//! activate cost {1} more to activate unless they're mana abilities.
//! Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with
//! flying.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tithe Taker
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 1);
static SPELLS_COST_MORE: RuleChange =
    RuleChange::spell_costs(Players::EachOpponent, Filter::Any, SpellCost::More(1));
static ABILITIES_COST_MORE: RuleChange = RuleChange::ability_costs(
    Players::EachOpponent,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 0,
        min_mana: 0,
        more: 1,
        only: CostedAbilities::Any,
        targeting: None,
    },
);

pub static CARD: CardDef = Printed::TitheTaker
    .abilities(&[
        Ability::rule_change(&SPELLS_COST_MORE).only_if(&Condition::TurnOf(Players::You)),
        Ability::rule_change(&ABILITIES_COST_MORE).only_if(&Condition::TurnOf(Players::You)),
        Ability::afterlife(&SPIRITS),
    ])
    .card()
    .creating(&[&SPIRIT]);
