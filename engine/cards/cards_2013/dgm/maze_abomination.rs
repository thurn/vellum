// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Abomination {5}{B}
//! Creature — Elemental, 4/5
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Multicolored creatures you control have deathtouch.
// End of the generated card header.
// Provisional (unread 151baedc8197, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeAbomination
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
