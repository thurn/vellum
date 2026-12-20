// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Pup {2}{G}
//! Creature — Wolf, 0/1
//!
//! When this creature enters, create a 2/2 green Wolf creature token.
// End of the generated card header.
// Phase draft bb92fc00f428: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Ferocious Pup
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::FerociousPup
    .abilities(&[when_enters(&create_tokens(you(), &WOLF, 1))])
    .card()
    .creating(&[&WOLF]);
