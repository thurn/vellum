// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakandan Shield Guard {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! When this creature enters, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Phase draft 7ab6e7080f42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Wakandan Shield Guard
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::WakandanShieldGuard
    .abilities(&[when_enters(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
