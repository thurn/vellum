// Generated from the card store by `just card header`: notes go below the end marker.
//! Carry Away {U}{U}
//! Enchantment — Aura
//!
//! Enchant Equipment
//! When this Aura enters, unattach enchanted Equipment.
//! You control enchanted Equipment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarryAway
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Equipment))),
        when_enters(&Effect::Unattach(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
