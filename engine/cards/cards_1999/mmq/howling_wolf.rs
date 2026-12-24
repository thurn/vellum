// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Wolf {2}{G}{G}
//! Creature — Wolf, 2/2
//!
//! When this creature enters, you may search your library for up to three cards named Howling Wolf,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread e860f848ca64, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingWolf
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Howling Wolf"),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        },
    ))])
    .card();
