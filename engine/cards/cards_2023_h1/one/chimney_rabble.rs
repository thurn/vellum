// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimney Rabble {3}{R}
//! Creature — Phyrexian Goblin Warrior, 3/3
//!
//! Haste
//! When this creature enters, create a 1/1 red Phyrexian Goblin creature token.
// End of the generated card header.
// Phase draft 6ea645d4b9fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Chimney Rabble
static PHYREXIAN_GOBLIN: CardDef = Token::PhyrexianGoblinToken.card();

pub static CARD: CardDef = Printed::ChimneyRabble
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&create_tokens(you(), &PHYREXIAN_GOBLIN, 1))])
    .card()
    .creating(&[&PHYREXIAN_GOBLIN]);
