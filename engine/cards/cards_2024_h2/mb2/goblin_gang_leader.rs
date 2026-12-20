// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Gang Leader {2}{R}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! When this creature enters, create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft 7680f306f476: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Gang Leader
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinGangLeader
    .abilities(&[when_enters(&create_tokens(you(), &GOBLIN, 2))])
    .card()
    .creating(&[&GOBLIN]);
