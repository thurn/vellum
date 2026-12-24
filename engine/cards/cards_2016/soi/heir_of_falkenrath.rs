// Generated from the card store by `just card header`: notes go below the end marker.
//! Heir of Falkenrath {1}{B}
//! Creature — Vampire, 2/1
//!
//! Discard a card: Transform this creature. Activate only once each turn.
//!
//! Heir to the Night
//! Creature — Vampire Berserker, 3/2
//!
//! Flying
// End of the generated card header.
// Provisional (unread 8cd28a3f7d5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HeirOfFalkenrath,
    PrintedShape::HeirOfFalkenrath,
    &[
        Printed::HeirOfFalkenrath.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::discard(Filter::Any),
        ]))
        .once_each_turn()
        .effect(&transform(this()))]),
        Printed::HeirToTheNight.keywords(Keywords::FLYING),
    ],
);
