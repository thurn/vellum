// Generated from the card store by `just card header`: notes go below the end marker.
//! Executioner's Hood {2}
//! Artifact — Equipment
//!
//! Equipped creature has intimidate. (This creature can't be blocked except by artifact creatures
//! and/or creatures that share a color with it.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 3ace7c01ccfe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExecutionersHood
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
