// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Field {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: This land deals 1 damage to each creature and each player."
// End of the generated card header.
// Provisional (unread cb6f824635cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousField
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(1),
    })])
    .card();
