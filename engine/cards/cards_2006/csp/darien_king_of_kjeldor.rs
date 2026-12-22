// Generated from the card store by `just card header`: notes go below the end marker.
//! Darien, King of Kjeldor {4}{W}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever you're dealt damage, you may create that many 1/1 white Soldier creature tokens.
// End of the generated card header.
// Phase draft eb993cb5ed0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Darien, King of Kjeldor
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::DarienKingOfKjeldor
    .abilities(&[
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, false)).effect(&may(
            you(),
            &create_tokens_arriving(you(), &SOLDIER, Amount::Carried, Arrival::NONE),
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
