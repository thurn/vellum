// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Ward {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from green. This effect doesn't remove this Aura.
// End of the generated card header.
// Provisional (unread 2ca47c3f0174, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::Colors(Colors::GREEN),
                SparedAuras::This,
            ))],
        }),
    ])
    .card();
