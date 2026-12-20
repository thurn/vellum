// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Rally {3}{R}{R}
//! Sorcery
//!
//! Create four 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft 59ff3914b3ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Rally
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinRally
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 4))])
    .card()
    .creating(&[&GOBLIN]);
