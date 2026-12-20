// Generated from the card store by `just card header`: notes go below the end marker.
//! Beskir Shieldmate {1}{W}
//! Creature — Human Warrior, 2/1
//!
//! When this creature dies, create a 1/1 white Human Warrior creature token.
// End of the generated card header.
// Phase draft 6e1f4c433853: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Beskir Shieldmate
static HUMAN_WARRIOR: CardDef = Token::HumanWarriorToken.card();

pub static CARD: CardDef = Printed::BeskirShieldmate
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &HUMAN_WARRIOR,
        1,
    ))])
    .card()
    .creating(&[&HUMAN_WARRIOR]);
