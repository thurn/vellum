// Generated from the card store by `just card header`: notes go below the end marker.
//! Bear's Companion {2}{G}{U}{R}
//! Creature — Human Warrior, 2/2
//!
//! When this creature enters, create a 4/4 green Bear creature token.
// End of the generated card header.
// Phase draft 7d43e1eed968: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Bear's Companion
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::BearsCompanion
    .abilities(&[when_enters(&create_tokens(you(), &BEAR, 1))])
    .card()
    .creating(&[&BEAR]);
