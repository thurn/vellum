// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Lashclaw {1}{R}
//! Creature — Lizard Warrior, 2/2
//!
//! {T}, Discard a card: Creatures you control gain haste until end of turn.
// End of the generated card header.
// Provisional (unread 619397ee0042, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoLashclaw
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ))])
    .card();
