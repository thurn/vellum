// Generated from the card store by `just card header`: notes go below the end marker.
//! Deduce {1}{U}
//! Instant
//!
//! Draw a card. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (unread 95198e751168, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::Deduce
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), investigate()]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
