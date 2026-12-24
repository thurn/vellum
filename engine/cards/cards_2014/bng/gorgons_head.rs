// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorgon's Head {1}
//! Artifact — Equipment
//!
//! Equipped creature has deathtouch.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 729e43c82113, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgonsHead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
