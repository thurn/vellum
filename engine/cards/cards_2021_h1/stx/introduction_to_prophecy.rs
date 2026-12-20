// Generated from the card store by `just card header`: notes go below the end marker.
//! Introduction to Prophecy {3}
//! Sorcery — Lesson
//!
//! Scry 2, then draw a card.
// End of the generated card header.
// Phase draft 9bf3b9a51580: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntroductionToProphecy
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .card();
