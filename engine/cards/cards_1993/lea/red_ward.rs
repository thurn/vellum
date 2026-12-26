// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Ward {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from red. This effect doesn't remove this Aura.
// End of the generated card header.
// Provisional (unread b128b68226ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::Colors(Colors::RED),
                SparedAuras::This,
            ))],
        }),
    ])
    .card();
