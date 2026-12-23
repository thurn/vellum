// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Raptors {4}{W}
//! Creature — Bird Soldier, 3/3
//!
//! Flying
//! As long as this creature is untapped, it gets +0/+2.
// End of the generated card header.
// Phase draft 40d4fa358872: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastleRaptors
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
