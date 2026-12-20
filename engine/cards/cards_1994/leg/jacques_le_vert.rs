// Generated from the card store by `just card header`: notes go below the end marker.
//! Jacques le Vert {1}{R}{G}{W}
//! Legendary Creature — Human Warrior, 3/2
//!
//! Green creatures you control get +0/+2.
// End of the generated card header.
// Phase draft 4e5d7f2ec46d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacquesLeVert
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
