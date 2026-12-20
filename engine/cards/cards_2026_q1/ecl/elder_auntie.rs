// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Auntie {2}{R}
//! Creature — Goblin Warlock, 2/2
//!
//! When this creature enters, create a 1/1 black and red Goblin creature token.
// End of the generated card header.
// Phase draft 70de33f388f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Elder Auntie
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::ElderAuntie
    .abilities(&[when_enters(&create_tokens(you(), &GOBLIN, 1))])
    .card()
    .creating(&[&GOBLIN]);
