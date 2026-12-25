// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of Duty and Reason {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from green and from blue.
// End of the generated card header.
// Provisional (unread 44557532a2ee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldOfDutyAndReason
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
            ],
        }),
    ])
    .card();
