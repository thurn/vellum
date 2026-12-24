// Generated from the card store by `just card header`: notes go below the end marker.
//! Pop Quiz {2}{U}
//! Instant
//!
//! Draw a card.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 71aa2341067c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PopQuiz
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), learn()]))])
    .card();
