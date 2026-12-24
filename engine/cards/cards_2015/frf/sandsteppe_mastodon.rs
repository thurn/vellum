// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandsteppe Mastodon {5}{G}{G}
//! Creature — Elephant, 5/5
//!
//! Reach
//! When this creature enters, bolster 5. (Choose a creature with the least toughness among
//! creatures you control and put five +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 94457acb1d27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandsteppeMastodon
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&bolster(5))])
    .card();
