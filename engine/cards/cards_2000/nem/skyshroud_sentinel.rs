// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Sentinel {2}{G}
//! Creature — Elf, 1/1
//!
//! When this creature enters, you may search your library for up to three cards named Skyshroud
//! Sentinel, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 44bf7989a15c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudSentinel
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Skyshroud Sentinel"),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        },
    ))])
    .card();
