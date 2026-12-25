// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Firemaw {3}{R}{R}
//! Creature — Hellion, 4/2
//!
//! Haste
//! When this creature enters, you may search your library and/or graveyard for a card named
//! Chandra, Flame's Catalyst, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
// End of the generated card header.
// Provisional (unread e3389309ba76, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasFiremaw
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Chandra, Flame's Catalyst"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))
    .joined(&[vellum_card::Join::And, vellum_card::Join::And])])
    .card();
