// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarfhold Champion {1}{W}
//! Creature — Dwarf Warrior, 3/1
//!
//! As long as this creature is equipped, it gets +0/+2.
// End of the generated card header.
// Provisional (unread 50e13f735584, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarfholdChampion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
