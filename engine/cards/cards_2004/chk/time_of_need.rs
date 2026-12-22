// Generated from the card store by `just card header`: notes go below the end marker.
//! Time of Need {1}{G}
//! Sorcery
//!
//! Search your library for a legendary creature card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft c295d2ae6a30: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
