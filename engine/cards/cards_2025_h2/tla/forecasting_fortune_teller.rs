// Generated from the card store by `just card header`: notes go below the end marker.
//! Forecasting Fortune Teller {1}{U}
//! Creature — Human Advisor Ally, 1/3
//!
//! When this creature enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Phase draft aa122c9ac3f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::ForecastingFortuneTeller
    .abilities(&[when_enters(&create_tokens(you(), &CLUE, 1))])
    .card()
    .creating(&[&CLUE]);
