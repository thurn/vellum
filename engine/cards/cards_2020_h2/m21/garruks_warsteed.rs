// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk's Warsteed {3}{G}{G}
//! Creature — Rhino, 3/5
//!
//! Vigilance
//! When this creature enters, you may search your library and/or graveyard for a card named Garruk,
//! Savage Herald, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread f8ece87493a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarruksWarsteed
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Garruk, Savage Herald"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
