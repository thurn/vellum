// Generated from the card store by `just card header`: notes go below the end marker.
//! Clarion Cathars {3}{W}
//! Creature — Human Knight, 3/3
//!
//! When this creature enters, create a 1/1 white Human creature token.
// End of the generated card header.
// Phase draft 7626e234e2ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Clarion Cathars
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::ClarionCathars
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN, 1))])
    .card()
    .creating(&[&HUMAN]);
