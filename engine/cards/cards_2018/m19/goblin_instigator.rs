// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Instigator {1}{R}
//! Creature — Goblin Rogue, 1/1
//!
//! When this creature enters, create a 1/1 red Goblin creature token.
// End of the generated card header.
// Phase draft ec27c2990dbd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Instigator
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinInstigator
    .abilities(&[when_enters(&create_tokens(you(), &GOBLIN, 1))])
    .card()
    .creating(&[&GOBLIN]);
