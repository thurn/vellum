// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue Leopard {2}{R}
//! Creature — Cat, 4/2
//!
//! Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 0d7b18c8b884, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RescueLeopard
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&may(
        you(),
        &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
    ))])
    .card();
