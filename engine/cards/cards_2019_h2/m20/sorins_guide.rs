// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin's Guide {3}{B}{B}
//! Creature — Vampire, 4/2
//!
//! When this creature enters, you may search your library and/or graveyard for a card named Sorin,
//! Vampire Lord, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread d96a2adaf278, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorinsGuide
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Sorin, Vampire Lord"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
