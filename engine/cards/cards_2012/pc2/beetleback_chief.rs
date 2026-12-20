// Generated from the card store by `just card header`: notes go below the end marker.
//! Beetleback Chief {2}{R}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! When this creature enters, create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft 18bb119b8529: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Beetleback Chief
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::BeetlebackChief
    .abilities(&[when_enters(&create_tokens(you(), &GOBLIN, 2))])
    .card()
    .creating(&[&GOBLIN]);
