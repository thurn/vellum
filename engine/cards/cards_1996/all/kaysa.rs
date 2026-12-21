// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaysa {3}{G}{G}
//! Legendary Creature — Elf Druid, 2/3
//!
//! Green creatures you control get +1/+1.
// End of the generated card header.
// Phase draft 6c1acfbd1266: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kaysa
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
