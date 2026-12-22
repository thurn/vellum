// Generated from the card store by `just card header`: notes go below the end marker.
//! Oathsworn Giant {4}{W}{W}
//! Creature — Giant Soldier, 3/4
//!
//! Vigilance
//! Other creatures you control get +0/+2 and have vigilance.
// End of the generated card header.
// Phase draft 17b8db847b14: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathswornGiant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(0, 2),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
