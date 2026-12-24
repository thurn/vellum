// Generated from the card store by `just card header`: notes go below the end marker.
//! Kobold Taskmaster {1}{R}
//! Creature — Kobold, 1/2
//!
//! Other Kobold creatures you control get +1/+0.
// End of the generated card header.
// Phase draft 9d5cd8eabd29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoboldTaskmaster
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kobold),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
