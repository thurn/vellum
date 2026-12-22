// Generated from the card store by `just card header`: notes go below the end marker.
//! Haazda Marshal {W}
//! Creature — Human Soldier, 1/1
//!
//! Whenever this creature and at least two other creatures attack, create a 1/1 white Soldier
//! creature token with lifelink.
// End of the generated card header.
// Phase draft 7fbe869f7972: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Haazda Marshal
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::HaazdaMarshal
    .abilities(&[
        Ability::triggered(&Trigger::BATTALION).effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
