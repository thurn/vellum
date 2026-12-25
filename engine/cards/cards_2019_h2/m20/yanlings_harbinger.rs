// Generated from the card store by `just card header`: notes go below the end marker.
//! Yanling's Harbinger {3}{U}{U}
//! Creature — Bird, 2/4
//!
//! Flying
//! When this creature enters, you may search your library and/or graveyard for a card named Mu
//! Yanling, Celestial Wind, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
// End of the generated card header.
// Provisional (unread 772195787c54, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YanlingsHarbinger
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Mu Yanling, Celestial Wind"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))
    .joined(&[vellum_card::Join::And, vellum_card::Join::And])])
    .card();
