// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelshaper Apprentice {2}{W}{W}
//! Creature — Human Soldier, 1/3
//!
//! {W}, {T}, Return this creature to its owner's hand: Search your library for an Equipment card,
//! reveal that card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 7daedf9ed6de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelshaperApprentice
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::RETURN_THIS],
    ))
    .effect(&search(
        you(),
        Filter::Subtype(Subtype::Equipment),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Card)),
        (3, Reference::It),
    ])])
    .card();
