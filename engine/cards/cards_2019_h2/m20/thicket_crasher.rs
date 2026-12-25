// Generated from the card store by `just card header`: notes go below the end marker.
//! Thicket Crasher {3}{G}
//! Creature — Elemental Rhino, 4/3
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Other Elementals you control have trample.
// End of the generated card header.
// Provisional (unread 2c6573411547, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThicketCrasher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Elemental),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
