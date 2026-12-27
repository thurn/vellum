// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo's Journal {5}
//! Legendary Artifact — Book
//!
//! At the beginning of your upkeep, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! {T}, Sacrifice three Clues: Search your library for a card, put that card into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 1720538b9164, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::TamiyosJournal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&investigate()),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Subtype(Subtype::Clue), 3),
        ]))
        .effect(&search(you(), Filter::Any, Found::ToHand)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card()
    .creating(&[&crate::tokens::CLUE]);
