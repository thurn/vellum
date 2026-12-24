// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Glider {5}{U}
//! Creature — Elemental, 3/5
//!
//! Flying
//! Multicolored creatures you control have flying.
// End of the generated card header.
// Provisional (unread b00f7e207093, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
