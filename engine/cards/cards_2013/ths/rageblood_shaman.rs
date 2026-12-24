// Generated from the card store by `just card header`: notes go below the end marker.
//! Rageblood Shaman {1}{R}{R}
//! Creature — Minotaur Shaman, 2/3
//!
//! Trample
//! Other Minotaur creatures you control get +1/+1 and have trample.
// End of the generated card header.
// Provisional (unread cace67882b56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagebloodShaman
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Minotaur),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
