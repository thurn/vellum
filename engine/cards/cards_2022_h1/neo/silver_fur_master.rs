// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver-Fur Master {U}{B}
//! Creature — Rat Ninja, 2/2
//!
//! Ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Ninjutsu abilities you activate cost {1} less to activate.
//! Other Ninja and Rogue creatures you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Ninjutsu abilities you activate cost {1} less to activate."
const NINJUTSU_COSTS_LESS: RuleChange = RuleChange::ability_costs(
    Players::You,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 1,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::Ninjutsu,
        targeting: None,
    },
);

pub static CARD: CardDef = Printed::SilverFurMaster
    .abilities(&[
        Ability::ninjutsu(mana("{U}{B}")),
        Ability::rule_change(&NINJUTSU_COSTS_LESS),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Ninja),
                    Filter::Subtype(Subtype::Rogue),
                ]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
