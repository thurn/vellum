// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle {3}{W}
//! Enchantment
//!
//! Untapped creatures you control get +0/+2.
// End of the generated card header.
// Phase draft 01439e87641c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Castle
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Not(&Filter::Tapped),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
