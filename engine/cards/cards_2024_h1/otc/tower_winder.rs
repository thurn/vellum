// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Winder {1}{G}
//! Creature — Snake, 1/1
//!
//! Reach, deathtouch
//! When this creature enters, search your library and/or graveyard for a card named Command Tower,
//! reveal it, and put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread a63aa3d007f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerWinder
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[when_enters(&Effect::SearchZones {
        searcher: Players::You,
        owner: &Players::You,
        zones: &[Zone::Library, Zone::Graveyard],
        filter: Filter::Named("Command Tower"),
        count: Amount::Fixed(1),
        found: Found::RevealToHand,
        either: true,
    })])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
