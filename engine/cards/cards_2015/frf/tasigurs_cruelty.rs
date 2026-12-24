// Generated from the card store by `just card header`: notes go below the end marker.
//! Tasigur's Cruelty {5}{B}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Each opponent discards two cards.
// End of the generated card header.
// Provisional (unread 8d177cf08042, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TasigursCruelty
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell().effect(&discard(each_opponent(), 2))])
    .card();
