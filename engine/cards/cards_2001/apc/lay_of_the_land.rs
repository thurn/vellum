// Generated from the card store by `just card header`: notes go below the end marker.
//! Lay of the Land {G}
//! Sorcery
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread a26320970ea4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LayOfTheLand
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::RevealToHand,
    ))])
    .card();
