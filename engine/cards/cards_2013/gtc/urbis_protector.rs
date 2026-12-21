// Generated from the card store by `just card header`: notes go below the end marker.
//! Urbis Protector {4}{W}{W}
//! Creature — Human Cleric, 1/1
//!
//! When this creature enters, create a 4/4 white Angel creature token with flying.
// End of the generated card header.
// Phase draft afa612a7f234: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Urbis Protector
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::UrbisProtector
    .abilities(&[when_enters(&create_tokens(you(), &ANGEL, 1))])
    .card()
    .creating(&[&ANGEL]);
