// Generated from the card store by `just card header`: notes go below the end marker.
//! Dictate of Heliod {3}{W}{W}
//! Enchantment
//!
//! Flash
//! Creatures you control get +2/+2.
// End of the generated card header.
// Phase draft 69bf65657544: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DictateOfHeliod
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
