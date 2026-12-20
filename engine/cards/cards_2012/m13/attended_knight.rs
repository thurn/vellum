// Generated from the card store by `just card header`: notes go below the end marker.
//! Attended Knight {2}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike
//! When this creature enters, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Phase draft bdc2c383d8bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Attended Knight
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::AttendedKnight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
