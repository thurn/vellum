// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenseeker {G}
//! Creature — Elf Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Search your library for a basic land card, reveal it, put it into your
//! hand, then shuffle.
// End of the generated card header.
// Phase draft f79c6d6c69fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
