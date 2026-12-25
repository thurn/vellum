// Generated from the card store by `just card header`: notes go below the end marker.
//! Excalibur, Sword of Eden {12}
//! Legendary Artifact — Equipment
//!
//! This spell costs {X} less to cast, where X is the total mana value of historic permanents you
//! control. (Artifacts, legendaries, and Sagas are historic.)
//! Equipped creature gets +10/+0 and has vigilance.
//! Equip legendary creature {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Equip legendary creature": a legendary creature you control.
static LEGENDARY_CREATURE: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]))];

pub static CARD: CardDef = Printed::ExcaliburSwordOfEden
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::ManaValue(
            permanents(Filter::All(&[Filter::Historic, yours()])),
        )))
        .on_the_stack(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(10, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip_quality(&LEGENDARY_CREATURE, mana("{2}")),
    ])
    .card();
