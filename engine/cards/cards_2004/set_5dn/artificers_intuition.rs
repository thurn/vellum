// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer's Intuition {1}{U}
//! Enchantment
//!
//! {U}, Discard an artifact card: Search your library for an artifact card with mana value 1 or
//! less, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread c5161c235a5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificersIntuition
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::discard(Filter::Types(Types::ARTIFACT))],
    ))
    .effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(1)]),
        Found::RevealToHand,
    ))])
    .card();
