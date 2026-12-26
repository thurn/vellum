// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Blessed Mount {3}{R}{W}
//! Creature — Dinosaur, 4/4
//!
//! When this creature enters, you may search your library and/or graveyard for a card named Huatli,
//! Dinosaur Knight, reveal it, then put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunBlessedMount
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Huatli, Dinosaur Knight"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
