// Generated from the card store by `just card header`: notes go below the end marker.
//! Cram Session {1}{B/G}
//! Sorcery
//!
//! You gain 4 life.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 448ce553958f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CramSession
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 4), learn()]))])
    .card();
