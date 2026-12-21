// Generated from the card store by `just card header`: notes go below the end marker.
//! Dig Through Time {6}{U}{U}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Look at the top seven cards of your library. Put two of them into your hand and the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Phase draft 3f2fa636328e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DigThroughTime
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell().effect(&dig(you(), 7, taken_into_hand(2), LibraryOrder::Any))])
    .card();
