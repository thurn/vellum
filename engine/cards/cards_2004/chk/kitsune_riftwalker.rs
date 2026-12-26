// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Riftwalker {1}{W}{W}
//! Creature — Fox Wizard, 2/1
//!
//! Protection from Spirits and from Arcane
// End of the generated card header.
// Provisional (unread 68be80a11ff0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsuneRiftwalker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[
            Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Spirit))),
            Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Arcane))),
        ],
    })])
    .card();
