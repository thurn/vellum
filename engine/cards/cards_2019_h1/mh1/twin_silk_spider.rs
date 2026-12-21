// Generated from the card store by `just card header`: notes go below the end marker.
//! Twin-Silk Spider {2}{G}
//! Creature — Spider, 1/2
//!
//! Reach
//! When this creature enters, create a 1/2 green Spider creature token with reach.
// End of the generated card header.
// Phase draft 69c7ca683c0a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Twin-Silk Spider
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::TwinSilkSpider
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&create_tokens(you(), &SPIDER, 1))])
    .card()
    .creating(&[&SPIDER]);
