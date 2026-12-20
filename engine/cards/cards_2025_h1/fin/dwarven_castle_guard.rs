// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Castle Guard {1}{W}
//! Creature — Dwarf Soldier, 2/1
//!
//! When this creature dies, create a 1/1 colorless Hero creature token.
// End of the generated card header.
// Phase draft 05fbb16b4324: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dwarven Castle Guard
static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = Printed::DwarvenCastleGuard
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &HERO, 1))])
    .card()
    .creating(&[&HERO]);
