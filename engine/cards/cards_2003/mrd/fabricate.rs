// Generated from the card store by `just card header`: notes go below the end marker.
//! Fabricate {2}{U}
//! Sorcery
//!
//! Search your library for an artifact card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 01533604db8d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fabricate
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::ARTIFACT),
        Found::RevealToHand,
    ))])
    .card();
