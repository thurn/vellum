// Generated from the card store by `just card header`: notes go below the end marker.
//! Survival of the Fittest {1}{G}
//! Enchantment
//!
//! {G}, Discard a creature card: Search your library for a creature card, reveal that card, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 1098b4074a54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurvivalOfTheFittest
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::discard(Filter::Types(Types::CREATURE))],
    ))
    .effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
