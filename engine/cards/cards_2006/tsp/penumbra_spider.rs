// Generated from the card store by `just card header`: notes go below the end marker.
//! Penumbra Spider {2}{G}{G}
//! Creature — Spider, 2/4
//!
//! Reach
//! When this creature dies, create a 2/4 black Spider creature token with reach.
// End of the generated card header.
// Phase draft 09fcd5c9490a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Penumbra Spider
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::PenumbraSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SPIDER, 1))])
    .card()
    .creating(&[&SPIDER]);
