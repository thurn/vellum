// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenacious Drone {1}{B}
//! Artifact Creature — Borg, 2/1
//!
//! When this creature dies, create a 1/1 colorless Borg artifact creature token.
// End of the generated card header.
// Phase draft b2638d4f9618: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Tenacious Drone
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::TenaciousDrone
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &BORG, 1))])
    .card()
    .creating(&[&BORG]);
