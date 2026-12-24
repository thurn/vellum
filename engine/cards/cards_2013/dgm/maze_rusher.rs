// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Rusher {5}{R}
//! Creature — Elemental, 6/3
//!
//! Haste
//! Multicolored creatures you control have haste.
// End of the generated card header.
// Provisional (unread 25379dfeef4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeRusher
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
