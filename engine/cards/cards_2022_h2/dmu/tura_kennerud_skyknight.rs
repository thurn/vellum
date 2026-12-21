// Generated from the card store by `just card header`: notes go below the end marker.
//! Tura Kennerüd, Skyknight {2}{W}{U}{U}
//! Legendary Creature — Human Knight, 3/3
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Phase draft 8f4b39df707d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Tura Kennerüd, Skyknight
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::TuraKennerudSkyknight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
