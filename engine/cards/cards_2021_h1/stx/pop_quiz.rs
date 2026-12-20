// Generated from the card store by `just card header`: notes go below the end marker.
//! Pop Quiz {2}{U}
//! Instant
//!
//! Draw a card.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Phase draft 71aa2341067c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PopQuiz
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), learn()]))])
    .card();
