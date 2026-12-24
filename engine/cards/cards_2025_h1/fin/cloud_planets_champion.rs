// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud, Planet's Champion {3}{R}{W}
//! Legendary Creature — Human Soldier Mercenary, 4/4
//!
//! During your turn, as long as Cloud is equipped, it has double strike and indestructible. (This
//! creature deals both first-strike and regular combat damage. Damage and effects that say
//! "destroy" don't destroy this creature.)
//! Equip abilities you activate that target Cloud cost {2} less to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudPlanetsChampion
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::All(&[
                Condition::TurnOf(Players::You),
                Condition::Is(Objects::This, Filter::Equipped),
            ])),
            modifications: &[Modification::AddKeywords(
                Keywords::DOUBLE_STRIKE.union(Keywords::INDESTRUCTIBLE),
            )],
        }),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: Some(&Filter::OneOf(&Objects::This)),
            },
        )),
    ])
    .card();
