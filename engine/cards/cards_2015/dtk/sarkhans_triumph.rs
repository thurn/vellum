// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Triumph {2}{R}
//! Instant
//!
//! Search your library for a Dragon creature card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 5f756a33a3b4, rulings, ui): `just set debt` says what is left to settle.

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
