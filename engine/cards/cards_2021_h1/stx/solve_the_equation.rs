// Generated from the card store by `just card header`: notes go below the end marker.
//! Solve the Equation {2}{U}
//! Sorcery
//!
//! Search your library for an instant or sorcery card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread d9a3cb1205de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolveTheEquation
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Found::RevealToHand,
    ))])
    .card();
