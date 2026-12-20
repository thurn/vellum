// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Blessing {3}{G}{G}{W}
//! Enchantment
//!
//! Creatures you control get +3/+3.
// End of the generated card header.
// Phase draft badbf00fc832: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveBlessing
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
