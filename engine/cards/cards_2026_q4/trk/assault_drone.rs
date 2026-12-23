// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault Drone {3}{B}
//! Artifact Creature — Borg, 2/4
//!
//! Artifact creatures you control get +1/+0.
// End of the generated card header.
// Phase draft ce92bd8ddb78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssaultDrone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
