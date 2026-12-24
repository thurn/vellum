// Generated from the card store by `just card header`: notes go below the end marker.
//! Mad Prophet {3}{R}
//! Creature — Human Shaman, 2/2
//!
//! Haste
//! {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread 7897f9cc1d0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadProphet
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
