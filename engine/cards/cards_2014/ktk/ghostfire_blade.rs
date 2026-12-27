// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostfire Blade {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Equip {3}
//! This Equipment's equip ability costs {2} less to activate if it targets a colorless creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostfireBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{3}")),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::OneOf(&Objects::This)),
                mana_abilities: false,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: Some(&Filter::All(&[creature(), Filter::Colorless])),
            },
        )),
    ])
    .card();
