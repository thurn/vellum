// Generated from the card store by `just card header`: notes go below the end marker.
//! Introduction to Prophecy {3}
//! Sorcery — Lesson
//!
//! Scry 2, then draw a card.
// End of the generated card header.
// Provisional (unread 9bf3b9a51580, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntroductionToProphecy
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .card();
