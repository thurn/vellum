// Generated from the card store by `just card header`: notes go below the end marker.
//! Cobbled Wings {2}
//! Artifact — Equipment
//!
//! Equipped creature has flying.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 4627a67c8cb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CobbledWings
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
