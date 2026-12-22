// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarfhold Champion {1}{W}
//! Creature — Dwarf Warrior, 3/1
//!
//! As long as this creature is equipped, it gets +0/+2.
// End of the generated card header.
// Phase draft 50e13f735584: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarfholdChampion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
