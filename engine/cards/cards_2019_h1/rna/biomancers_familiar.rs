// Generated from the card store by `just card header`: notes go below the end marker.
//! Biomancer's Familiar {G}{U}
//! Creature — Mutant, 2/2
//!
//! Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce
//! the mana in that cost to less than one mana.
//! {T}: The next time target creature adapts this turn, it adapts as though it had no +1/+1
//! counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiomancersFamiliar
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                mana_abilities: true,
                less: 2,
                min_mana: 1,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::AdaptAsBare(target()),
            ))),
    ])
    .card();
