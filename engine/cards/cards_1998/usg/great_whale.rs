// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Whale {5}{U}{U}
//! Creature — Whale, 5/5
//!
//! When this creature enters, untap up to seven lands.
// End of the generated card header.
// Provisional (unread 7a78cfa50329, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatWhale
    .abilities(&[when_enters(&untap_up_to(
        you(),
        7,
        permanents(Filter::Types(Types::LAND)),
    ))])
    .card();
