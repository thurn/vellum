// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood Weaver {3}{G}
//! Creature — Spider, 2/4
//!
//! Reach
//! When this creature dies, create a 1/2 green Spider creature token with reach.
// End of the generated card header.
// Phase draft a31c2545512b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Brood Weaver
static SPIDER: CardDef = Token::SpiderTokenG.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::BroodWeaver
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SPIDER, 1))])
    .card()
    .creating(&[&SPIDER]);
