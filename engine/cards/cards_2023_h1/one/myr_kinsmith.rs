// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Kinsmith {4}
//! Artifact Creature — Myr, 3/1
//!
//! When this creature enters, you may search your library for a Myr card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (unread cf8c8ecf7f4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrKinsmith
    .abilities(&[when_enters(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Myr), Found::RevealToHand),
    ))])
    .card();
