// Generated from the card store by `just card header`: notes go below the end marker.
//! Squadron Hawk {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, you may search your library for up to three cards named Squadron
//! Hawk, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 124c17e63a1f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquadronHawk
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Squadron Hawk"),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        },
    ))])
    .card();
