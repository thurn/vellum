// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromkirk Captain {1}{B}{R}
//! Creature — Vampire Soldier, 2/2
//!
//! First strike
//! Other Vampire creatures you control get +1/+1 and have first strike.
// End of the generated card header.
// Provisional (unread 0cbbdabdc1ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromkirkCaptain
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Vampire),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
