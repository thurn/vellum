// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief of the Scale {W}{B}
//! Creature — Human Warrior, 2/3
//!
//! Other Warrior creatures you control get +0/+1.
// End of the generated card header.
// Phase draft c20847b57516: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChiefOfTheScale
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Warrior),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
