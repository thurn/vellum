// Generated from the card store by `just card header`: notes go below the end marker.
//! Fauna Shaman {1}{G}
//! Creature — Elf Shaman, 2/2
//!
//! {G}, {T}, Discard a creature card: Search your library for a creature card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 0dc3de61d77a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaunaShaman
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[
            CostPart::TAP,
            CostPart::discard(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealToHand,
    ))])
    .card();
