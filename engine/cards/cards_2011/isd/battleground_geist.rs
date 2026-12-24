// Generated from the card store by `just card header`: notes go below the end marker.
//! Battleground Geist {4}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Other Spirit creatures you control get +1/+0.
// End of the generated card header.
// Phase draft d66153c79aea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlegroundGeist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
