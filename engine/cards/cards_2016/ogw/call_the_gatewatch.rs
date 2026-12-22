// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Gatewatch {2}{W}
//! Sorcery
//!
//! Search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 0e6596b70ec4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallTheGatewatch
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::PLANESWALKER),
        Found::RevealToHand,
    ))])
    .card();
