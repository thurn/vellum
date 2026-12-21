// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of the Provinces {4}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! When this creature enters, create a 1/1 white Human creature token.
// End of the generated card header.
// Phase draft ed6472c1988b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Voice of the Provinces
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::VoiceOfTheProvinces
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN, 1))])
    .card()
    .creating(&[&HUMAN]);
