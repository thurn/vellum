// Generated from the card store by `just card header`: notes go below the end marker.
//! Well-Worn Spatula {1}
//! Artifact — Equipment
//!
//! When this Equipment enters, you gain 2 life.
//! Equipped creature gets +1/+1.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread fbd93b4b6927, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellWornSpatula
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
