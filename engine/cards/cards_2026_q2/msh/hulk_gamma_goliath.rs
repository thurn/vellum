// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulk, Gamma Goliath {3}{R}{G}
//! Legendary Creature — Gamma Berserker Hero, 6/5
//!
//! Reach, trample
//! Power-up abilities of other creatures you control cost {3} less to activate.
//! Power-up — {6}{R}{G}: Put five +1/+1 counters on Hulk. (Activate each power-up ability only
//! once. Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Power-up abilities of other creatures you control cost {3} less to activate."
static CHEAPER_POWER_UPS: RuleChange = RuleChange::ability_costs(
    Players::EachPlayer,
    AbilityCost {
        sources: AbilitySources::Others(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        mana_abilities: true,
        less: 3,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::PowerUp,
        targeting: None,
    },
);

pub static CARD: CardDef = Printed::HulkGammaGoliath
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&CHEAPER_POWER_UPS),
        Ability::activated(Cost::mana(mana("{6}{R}{G}")))
            .power_up()
            .effect(&add_counters(this(), CounterKind::PlusOne, 5)),
    ])
    .card();
