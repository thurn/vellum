// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko, Avatar Hunter {3}{R}{R}
//! Legendary Creature — Human Noble, 4/5
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever you cast a red spell, create a 2/2 red Soldier creature token.
// End of the generated card header.
// Phase draft bf64c87ab392: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Zuko, Avatar Hunter
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::ZukoAvatarHunter
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
