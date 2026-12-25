// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Fist {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature gets +2/+0.
//! {R}, Sacrifice this Aura: This Aura deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 1390ad88350c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoFist
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])])
    .card();
