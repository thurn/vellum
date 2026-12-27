// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarscale Ritual {1}{U/B}
//! Sorcery
//!
//! As an additional cost to cast this spell, put a -1/-1 counter on a creature you control.
//! Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarscaleRitual
    .additional_cost(&[CostPart::blight(1)])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
