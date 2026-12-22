// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Strands {3}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, scry 2.
//! Enchanted creature gets +3/+3.
// End of the generated card header.
// Phase draft e3160a798844: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfStrands
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&scry(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();
