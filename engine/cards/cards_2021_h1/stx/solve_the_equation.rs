// Generated from the card store by `just card header`: notes go below the end marker.
//! Solve the Equation {2}{U}
//! Sorcery
//!
//! Search your library for an instant or sorcery card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft d9a3cb1205de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolveTheEquation
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Found::RevealToHand,
    ))])
    .card();
