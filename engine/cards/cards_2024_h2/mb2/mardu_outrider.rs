// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Outrider {1}{B}{B}
//! Creature — Orc Warrior, 5/5
//!
//! As an additional cost to cast this spell, discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduOutrider
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .card();
