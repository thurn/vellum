// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Law and Grace {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from black and from red.
// End of the generated card header.
// Provisional (unread bcf61d2efcee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskOfLawAndGrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddProtection(Protection::Colors(Colors::BLACK)),
                Modification::AddProtection(Protection::Colors(Colors::RED)),
            ],
        }),
    ])
    .card();
