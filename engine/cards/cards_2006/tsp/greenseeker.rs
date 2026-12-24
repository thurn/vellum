// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenseeker {G}
//! Creature — Elf Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Search your library for a basic land card, reveal it, put it into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (unread f79c6d6c69fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Greenseeker
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::RevealToHand,
    ))])
    .card();
