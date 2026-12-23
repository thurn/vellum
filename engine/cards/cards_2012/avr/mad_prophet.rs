// Generated from the card store by `just card header`: notes go below the end marker.
//! Mad Prophet {3}{R}
//! Creature — Human Shaman, 2/2
//!
//! Haste
//! {T}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft 7897f9cc1d0e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadProphet
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
