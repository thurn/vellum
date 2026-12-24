// Generated from the card store by `just card header`: notes go below the end marker.
//! Kobold Drill Sergeant {1}{R}
//! Creature — Kobold Soldier, 1/2
//!
//! Other Kobold creatures you control get +0/+1 and have trample.
// End of the generated card header.
// Phase draft 2f32095779ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoboldDrillSergeant
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kobold),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(0, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
