// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Strifeknight {2}{R}
//! Creature — Spirit Knight, 3/3
//!
//! Haste
//! {T}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft 69a40d27c354: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingStrifeknight
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
