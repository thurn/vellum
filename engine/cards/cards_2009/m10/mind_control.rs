// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Control {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
// End of the generated card header.
// Provisional (unread 519e5a70e6d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindControl
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
