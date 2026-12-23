// Generated from the card store by `just card header`: notes go below the end marker.
//! Starbreach Whale {4}{U}
//! Creature — Whale, 3/5
//!
//! Flying
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! Warp {1}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft 999cdbcbc675: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarbreachWhale
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&surveil(you(), 2))])
    .casting(&[CastingOption::warp(mana("{1}{U}"))])
    .card();
