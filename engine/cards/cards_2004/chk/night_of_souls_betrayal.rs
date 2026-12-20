// Generated from the card store by `just card header`: notes go below the end marker.
//! Night of Souls' Betrayal {2}{B}{B}
//! Legendary Enchantment
//!
//! All creatures get -1/-1.
// End of the generated card header.
// Phase draft 157f51aa9e43: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightOfSoulsBetrayal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
