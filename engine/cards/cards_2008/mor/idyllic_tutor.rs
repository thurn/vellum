// Generated from the card store by `just card header`: notes go below the end marker.
//! Idyllic Tutor {2}{W}
//! Sorcery
//!
//! Search your library for an enchantment card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft b51057ce27da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdyllicTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::ENCHANTMENT),
        Found::RevealToHand,
    ))])
    .card();
