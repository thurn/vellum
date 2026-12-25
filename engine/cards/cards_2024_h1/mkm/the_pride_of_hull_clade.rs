// Generated from the card store by `just card header`: notes go below the end marker.
//! The Pride of Hull Clade {10}{G}
//! Legendary Creature — Crocodile Elk Turtle, 2/15
//!
//! This spell costs {X} less to cast, where X is the total toughness of creatures you control.
//! Defender
//! {2}{U}{U}: Until end of turn, target creature you control gets +1/+0, gains "Whenever this
//! creature deals combat damage to a player, draw cards equal to its toughness," and can attack as
//! though it didn't have defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThePrideOfHullClade
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Toughness(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
        ))
        .on_the_stack()
        .where_x(),
        Ability::activated(Cost::mana(mana("{2}{U}{U}")))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0), Modification::grant(0)],
                    Duration::EndOfTurn,
                ),
                Effect::ChangeRule {
                    rule: &attack_despite_defender(target()),
                    duration: Duration::EndOfTurn,
                },
            ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Toughness(this()),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
