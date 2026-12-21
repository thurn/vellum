// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Up Arms {4}{W}
//! Instant
//!
//! Create three 1/1 white Warrior creature tokens.
// End of the generated card header.
// Phase draft ee0da02cfe12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Take Up Arms
static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::TakeUpArms
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WARRIOR, 3))])
    .card()
    .creating(&[&WARRIOR]);
