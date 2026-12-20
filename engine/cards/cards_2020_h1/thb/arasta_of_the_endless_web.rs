// Generated from the card store by `just card header`: notes go below the end marker.
//! Arasta of the Endless Web {2}{G}{G}
//! Legendary Enchantment Creature — Spider, 3/5
//!
//! Reach
//! Whenever an opponent casts an instant or sorcery spell, create a 1/2 green Spider creature token
//! with reach.
// End of the generated card header.
// Phase draft 3c2daab7ed69: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Arasta of the Endless Web
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::ArastaOfTheEndlessWeb
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, instant_or_sorcery()))
            .effect(&create_tokens(you(), &SPIDER, 1)),
    ])
    .card()
    .creating(&[&SPIDER]);
