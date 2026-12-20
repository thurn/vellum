// Generated from the card store by `just card header`: notes go below the end marker.
//! Maalfeld Twins {5}{B}
//! Creature — Zombie, 4/4
//!
//! When this creature dies, create two 2/2 black Zombie creature tokens.
// End of the generated card header.
// Phase draft ddce9400b771: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Maalfeld Twins
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::MaalfeldTwins
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ZOMBIE, 2))])
    .card()
    .creating(&[&ZOMBIE]);
