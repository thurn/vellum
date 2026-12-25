// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradise Mantle {0}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}: Add one mana of any color."
//! Equip {1}
// End of the generated card header.
// Provisional (unread 2a3f85b20f8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadiseMantle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
