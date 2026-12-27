// Generated from the card store by `just card header`: notes go below the end marker.
//! Messenger's Speed {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has trample and haste.
// End of the generated card header.
// Provisional (unread 2f6a9443b56d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MessengersSpeed
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )],
        }),
    ])
    .card();
