// Generated from the card store by `just card header`: notes go below the end marker.
//! Hop to It {2}{W}
//! Sorcery
//!
//! Create three 1/1 white Rabbit creature tokens.
// End of the generated card header.
// Phase draft 8001bb882618: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hop to It
static RABBIT: CardDef = Token::RabbitToken.card();

pub static CARD: CardDef = Printed::HopToIt
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &RABBIT, 3))])
    .card()
    .creating(&[&RABBIT]);
