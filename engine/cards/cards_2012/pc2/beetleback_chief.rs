// Generated from the card store by `just card header`: notes go below the end marker.
//! Beetleback Chief {2}{R}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! When this creature enters, create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (unread 18bb119b8529, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Beetleback Chief
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::BeetlebackChief
    .abilities(&[when_enters(&create_tokens(you(), &GOBLIN, 2))])
    .card()
    .creating(&[&GOBLIN]);
