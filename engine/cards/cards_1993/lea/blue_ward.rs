// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Ward {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from blue. This effect doesn't remove this Aura.
// End of the generated card header.
// Provisional (unread be8a13c96f61, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlueWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::Colors(Colors::BLUE),
                SparedAuras::This,
            ))],
        }),
    ])
    .card();
