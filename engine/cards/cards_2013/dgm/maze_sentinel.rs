// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Sentinel {5}{W}
//! Creature — Elemental, 3/6
//!
//! Vigilance
//! Multicolored creatures you control have vigilance.
// End of the generated card header.
// Provisional (unread 988f0a424b54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeSentinel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
