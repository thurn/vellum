// Generated from the card store by `just card header`: notes go below the end marker.
//! Garrison Cat {W}
//! Creature — Cat, 1/1
//!
//! When this creature dies, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Phase draft f59aa324dba7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Garrison Cat
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::GarrisonCat
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &HUMAN_SOLDIER,
        1,
    ))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
