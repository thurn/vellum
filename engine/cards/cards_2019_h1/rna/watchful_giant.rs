// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchful Giant {5}{W}
//! Creature — Giant Soldier, 3/6
//!
//! When this creature enters, create a 1/1 white Human creature token.
// End of the generated card header.
// Phase draft 0fc3ab200b87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Watchful Giant
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::WatchfulGiant
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN, 1))])
    .card()
    .creating(&[&HUMAN]);
