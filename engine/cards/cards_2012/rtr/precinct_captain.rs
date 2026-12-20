// Generated from the card store by `just card header`: notes go below the end marker.
//! Precinct Captain {W}{W}
//! Creature — Human Soldier, 2/2
//!
//! First strike
//! Whenever this creature deals combat damage to a player, create a 1/1 white Soldier creature
//! token.
// End of the generated card header.
// Phase draft 635ec383db59: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Precinct Captain
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::PrecinctCaptain
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &SOLDIER,
            1,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
