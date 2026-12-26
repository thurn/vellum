// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Mantle {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has protection from creatures.
// End of the generated card header.
// Provisional (unread 1f25f5990410, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritMantle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddProtection(Protection::From(&Filter::Types(Types::CREATURE))),
            ],
        }),
    ])
    .card();
