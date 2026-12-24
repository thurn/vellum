// Generated from the card store by `just card header`: notes go below the end marker.
//! Trapmaker's Snare {1}{U}
//! Instant
//!
//! Search your library for a Trap card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 22ec4587aa37, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapmakersSnare
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Subtype(Subtype::Trap),
        Found::RevealToHand,
    ))])
    .card();
