// Generated from the card store by `just card header`: notes go below the end marker.
//! Crucible of Fire {3}{R}
//! Enchantment
//!
//! Dragon creatures you control get +3/+3.
// End of the generated card header.
// Phase draft a349490fa601: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrucibleOfFire
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Dragon),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
