// Generated from the card store by `just card header`: notes go below the end marker.
//! Forecasting Fortune Teller {1}{U}
//! Creature — Human Advisor Ally, 1/3
//!
//! When this creature enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (unread aa122c9ac3f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::ForecastingFortuneTeller
    .abilities(&[when_enters(&create_tokens(you(), &CLUE, 1))])
    .card()
    .creating(&[&CLUE]);
