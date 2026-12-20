// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidepool Turtle {3}{U}
//! Creature — Turtle, 2/5
//!
//! {2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 1be2f367243a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidepoolTurtle
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&scry(you(), 1))])
    .card();
