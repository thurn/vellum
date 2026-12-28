// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Steelshaper {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! Equip costs you pay cost {1} less.
//! As long as this creature is equipped, each creature you control that's a Soldier or a Knight
//! gets +1/+1.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokSteelshaper
    .abilities(&[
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
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Soldier),
                    Filter::Subtype(Subtype::Knight),
                ]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
