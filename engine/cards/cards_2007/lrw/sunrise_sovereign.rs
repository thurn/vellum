// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunrise Sovereign {5}{R}
//! Creature — Giant Warrior, 5/5
//!
//! Other Giant creatures you control get +2/+2 and have trample.
// End of the generated card header.
// Provisional (unread be65a4618b1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunriseSovereign
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Giant),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
