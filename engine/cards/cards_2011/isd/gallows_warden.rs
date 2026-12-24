// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallows Warden {4}{W}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Other Spirit creatures you control get +0/+1.
// End of the generated card header.
// Phase draft ee4e39370157: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallowsWarden
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
