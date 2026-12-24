// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisper Agent {1}{U/B}{U/B}
//! Creature — Human Rogue, 3/2
//!
//! Flash
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread a920d8b0a04b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperAgent
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&surveil(you(), 1))])
    .card();
