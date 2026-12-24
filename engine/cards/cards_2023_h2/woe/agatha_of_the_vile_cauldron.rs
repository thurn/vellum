// Generated from the card store by `just card header`: notes go below the end marker.
//! Agatha of the Vile Cauldron {R}{G}
//! Legendary Creature — Human Warlock, 1/1
//!
//! Activated abilities of creatures you control cost {X} less to activate, where X is Agatha's
//! power. This effect can't reduce the mana in that cost to less than one mana.
//! {4}{R}{G}: Other creatures you control get +1/+1 and gain trample and haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgathaOfTheVileCauldron
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs_less_by(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    yours(),
                ])),
                mana_abilities: true,
                less: 0,
                min_mana: 1,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
            &Amount::Power(this()),
        )),
        Ability::activated(Cost::mana(mana("{4}{R}{G}"))).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                yours(),
            ]))),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
