// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Tutor {W}
//! Instant
//!
//! Search your library for a planeswalker card, reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 48a37f38b713, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::PLANESWALKER),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
