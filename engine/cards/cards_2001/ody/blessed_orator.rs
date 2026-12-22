// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Orator {3}{W}
//! Creature — Human Cleric, 1/4
//!
//! Other creatures you control get +0/+1.
// End of the generated card header.
// Phase draft 18617af087b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedOrator
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
