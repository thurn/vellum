// Generated from the card store by `just card header`: notes go below the end marker.
//! Animal Boneyard {2}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's
//! toughness."
// End of the generated card header.
// Provisional (unread 2bc4d6a68678, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimalBoneyard
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
