// Generated from the card store by `just card header`: notes go below the end marker.
//! Time of Need {1}{G}
//! Sorcery
//!
//! Search your library for a legendary creature card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread c295d2ae6a30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeOfNeed
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]),
        Found::RevealToHand,
    ))])
    .card();
