// Generated from the card store by `just card header`: notes go below the end marker.
//! Vibranium Energy Daggers {1}
//! Artifact — Equipment
//!
//! Indestructible (Effects that say "destroy" don't destroy this Equipment.)
//! Equipped creature gets +2/+2.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 598fec9e0801, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VibraniumEnergyDaggers
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
