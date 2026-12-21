// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Freedom Fighters {2}{R}
//! Creature — Human Rebel Ally, 2/1
//!
//! Haste
//! When this creature enters, create a 1/1 white Ally creature token.
// End of the generated card header.
// Phase draft 928f82ac4381: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Treetop Freedom Fighters
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::TreetopFreedomFighters
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&create_tokens(you(), &ALLY, 1))])
    .card()
    .creating(&[&ALLY]);
