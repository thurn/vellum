// Generated from the card store by `just card header`: notes go below the end marker.
//! Rummaging Goblin {2}{R}
//! Creature — Goblin Rogue, 1/1
//!
//! {T}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft 40f00203d238: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RummagingGoblin
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
