// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravpack Monoist {2}{B}
//! Creature — Human Scout, 2/1
//!
//! Flying
//! When this creature dies, create a tapped 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Phase draft 587392f8e3ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Gravpack Monoist
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::GravpackMonoist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tapped_tokens(you(), &ROBOT, 1)),
    ])
    .card()
    .creating(&[&ROBOT]);
