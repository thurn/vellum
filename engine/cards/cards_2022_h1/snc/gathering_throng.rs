// Generated from the card store by `just card header`: notes go below the end marker.
//! Gathering Throng {2}{W}
//! Creature — Human Citizen, 3/1
//!
//! When this creature enters, you may search your library for any number of cards named Gathering
//! Throng, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread a1bb1372436c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatheringThrong
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Gathering Throng"),
            count: Amount::Fixed(u8::MAX),
            found: Found::RevealToHand,
        },
    ))])
    .card();
