// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechanized Ninja Cavalry {1}{R/W}
//! Artifact Creature — Robot Ninja, 1/1
//!
//! When this creature enters, create a 1/1 colorless Robot artifact creature token.
// End of the generated card header.
// Phase draft 5a58002bbfc8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Mechanized Ninja Cavalry
static ROBOT: CardDef = Token::RobotToken.card();

pub static CARD: CardDef = Printed::MechanizedNinjaCavalry
    .abilities(&[when_enters(&create_tokens(you(), &ROBOT, 1))])
    .card()
    .creating(&[&ROBOT]);
