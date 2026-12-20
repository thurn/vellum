// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandon Attachments {1}{U/R}
//! Instant — Lesson
//!
//! You may discard a card. If you do, draw two cards.
// End of the generated card header.
// Phase draft 8bf6044e2d78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbandonAttachments
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 2)),
    ]))])
    .card();
