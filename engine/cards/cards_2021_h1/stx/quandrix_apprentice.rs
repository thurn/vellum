// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Apprentice {G}{U}
//! Creature — Human Wizard, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, look at the top three cards
//! of your library. You may reveal a land card from among them and put that card into your hand.
//! Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread aa78c5835ebe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixApprentice
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&dig(
        you(),
        3,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::LAND))),
        LibraryOrder::Any,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
