// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Wanderglyph {1}{R}
//! Artifact Creature — Golem, 2/2
//!
//! Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 358cfc3e2e87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolatileWanderglyph
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&may(
        you(),
        &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
    ))])
    .card();
