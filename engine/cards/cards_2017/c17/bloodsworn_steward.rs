// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsworn Steward {2}{R}{R}
//! Creature — Vampire Knight, 4/4
//!
//! Flying
//! Commander creatures you control get +2/+2 and have haste.
// End of the generated card header.
// Phase draft 558d600e5735: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodswornSteward
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Commander,
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
