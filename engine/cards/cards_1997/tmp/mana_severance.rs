// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Severance {1}{U}
//! Sorcery
//!
//! Search your library for any number of land cards, exile them, then shuffle.
// End of the generated card header.
// Provisional (unread ab6ead9f24ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaSeverance
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::LAND),
        count: Amount::Fixed(u8::MAX),
        found: Found::Exile,
    })])
    .card();
