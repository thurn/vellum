// Generated from the card store by `just card header`: notes go below the end marker.
//! Battalion Foot Soldier {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature enters, you may search your library for any number of cards named Battalion
//! Foot Soldier, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 2a622ec8e588, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattalionFootSoldier
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Battalion Foot Soldier"),
            count: Amount::Fixed(u8::MAX),
            found: Found::RevealToHand,
        },
    ))])
    .card();
