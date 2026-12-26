// Generated from the card store by `just card header`: notes go below the end marker.
//! Tilonalli's Crown {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, it deals 1 damage to enchanted creature.
//! Enchanted creature gets +3/+0 and has trample.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TilonallisCrown
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::AttachedTo),
            amount: Amount::Fixed(1),
        }),
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
