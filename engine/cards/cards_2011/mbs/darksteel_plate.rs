// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Plate {3}
//! Artifact — Equipment
//!
//! Indestructible
//! Equipped creature has indestructible.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 957fd1455a2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelPlate
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
