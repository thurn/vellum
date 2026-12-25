// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Wavecaster {3}{U}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Flash
//! When this creature enters, you may search your library and/or graveyard for a card named Teferi,
//! Timeless Voyager, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread 45a64df3b7eb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisWavecaster
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Teferi, Timeless Voyager"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
