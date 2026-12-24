// Generated from the card store by `just card header`: notes go below the end marker.
//! Andromedan Automatons {2}{W}
//! Artifact Creature — Android, 3/1
//!
//! When this creature enters, you may search your library for any number of cards named Andromedan
//! Automatons, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 73eff4402d87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AndromedanAutomatons
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Andromedan Automatons"),
            count: Amount::Fixed(u8::MAX),
            found: Found::RevealToHand,
        },
    ))])
    .card();
