// Generated from the card store by `just card header`: notes go below the end marker.
//! Kite Shield {0}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 116cb3e8f78f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiteShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
