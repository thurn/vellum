// Generated from the card store by `just card header`: notes go below the end marker.
//! Head of the Homestead {3}{G/W}{G/W}
//! Creature — Rabbit Citizen, 3/2
//!
//! When this creature enters, create two 1/1 white Rabbit creature tokens.
// End of the generated card header.
// Phase draft 6a8e9eeb9f14: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Head of the Homestead
static RABBIT: CardDef = Token::RabbitToken.card();

pub static CARD: CardDef = Printed::HeadOfTheHomestead
    .abilities(&[when_enters(&create_tokens(you(), &RABBIT, 2))])
    .card()
    .creating(&[&RABBIT]);
