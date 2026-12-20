// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Greatsword {4}{R}
//! Artifact — Equipment
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Equipped creature gets +3/+1 and has trample.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft e04b7aa76921: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianGreatsword
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
