// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Forerunner {3}{U}{B}
//! Creature — Human Wizard, 3/3
//!
//! Flash
//! When this creature enters, you may search your library and/or graveyard for a card named Ashiok,
//! Sculptor of Fears, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread 336c2ab24f07, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshioksForerunner
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Ashiok, Sculptor of Fears"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
