// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri, Storm of Stone {2}{R/W}{R/W}
//! Legendary Planeswalker — Nahiri, loyalty 6
//!
//! During your turn, creatures you control have first strike and equip abilities you activate cost
//! {1} less to activate.
//! −X: Nahiri deals X damage to target tapped creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_TURN: Condition = Condition::TurnOf(Players::You);

pub static CARD: CardDef = Printed::NahiriStormOfStone
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(YOUR_TURN),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: None,
            },
        ))
        .only_if(&YOUR_TURN),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
    ])
    .card();
