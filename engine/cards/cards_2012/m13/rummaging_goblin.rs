// Generated from the card store by `just card header`: notes go below the end marker.
//! Rummaging Goblin {2}{R}
//! Creature — Goblin Rogue, 1/1
//!
//! {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread 40f00203d238, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RummagingGoblin
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
