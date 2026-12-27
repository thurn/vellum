// Generated from the card store by `just card header`: notes go below the end marker.
//! Selective Memory {3}{U}
//! Sorcery
//!
//! Search your library for any number of nonland cards, exile them, then shuffle.
// End of the generated card header.
// Provisional (unread 7c9226466ed2, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelectiveMemory
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Not(&Filter::Types(Types::LAND)),
        count: Amount::Fixed(u8::MAX),
        found: Found::Exile,
    })])
    .card();
