// Generated from the card store by `just card header`: notes go below the end marker.
//! Domri's Nodorog {3}{R}{G}
//! Creature — Beast, 5/2
//!
//! Trample
//! When this creature enters, you may search your library and/or graveyard for a card named Domri,
//! City Smasher, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread 5612f29d37d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DomrisNodorog
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Domri, City Smasher"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
