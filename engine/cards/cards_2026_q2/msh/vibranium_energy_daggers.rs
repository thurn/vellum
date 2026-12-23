// Generated from the card store by `just card header`: notes go below the end marker.
//! Vibranium Energy Daggers {1}
//! Artifact — Equipment
//!
//! Indestructible (Effects that say "destroy" don't destroy this Equipment.)
//! Equipped creature gets +2/+2.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 598fec9e0801: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
