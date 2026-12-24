// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Strifeknight {2}{R}
//! Creature — Spirit Knight, 3/3
//!
//! Haste
//! {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread 69a40d27c354, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingStrifeknight
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
