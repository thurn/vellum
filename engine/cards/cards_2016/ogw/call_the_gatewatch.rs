// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Gatewatch {2}{W}
//! Sorcery
//!
//! Search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 0e6596b70ec4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallTheGatewatch
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::PLANESWALKER),
        Found::RevealToHand,
    ))])
    .card();
