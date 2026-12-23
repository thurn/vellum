// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempered Steel {1}{W}{W}
//! Enchantment
//!
//! Artifact creatures you control get +2/+2.
// End of the generated card header.
// Phase draft e943492d6e10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemperedSteel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
