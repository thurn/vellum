// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyknight Vanguard {R}{W}
//! Creature — Human Knight, 1/2
//!
//! Flying
//! Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and
//! attacking.
// End of the generated card header.
// Phase draft a6a4b8b99824: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Skyknight Vanguard
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SkyknightVanguard
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&create_attacking_tokens(
        you(),
        &SOLDIER,
        1,
        each_opponent(),
    ))])
    .card()
    .creating(&[&SOLDIER]);
