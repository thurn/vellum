// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandon Attachments {1}{U/R}
//! Instant — Lesson
//!
//! You may discard a card. If you do, draw two cards.
// End of the generated card header.
// Provisional (unread 8bf6044e2d78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbandonAttachments
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 2)),
    ]))])
    .card();
