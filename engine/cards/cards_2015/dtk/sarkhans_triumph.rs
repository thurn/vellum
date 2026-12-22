// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Triumph {2}{R}
//! Instant
//!
//! Search your library for a Dragon creature card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 5f756a33a3b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansTriumph
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Dragon),
        ]),
        Found::RevealToHand,
    ))])
    .card();
