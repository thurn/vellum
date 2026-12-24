// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggressive Mammoth {3}{G}{G}{G}
//! Creature — Elephant, 8/8
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Other creatures you control have trample.
// End of the generated card header.
// Provisional (unread 4d22a20f25c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AggressiveMammoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
