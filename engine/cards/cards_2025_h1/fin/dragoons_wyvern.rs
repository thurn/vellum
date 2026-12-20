// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragoon's Wyvern {2}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! When this creature enters, create a 1/1 colorless Hero creature token.
// End of the generated card header.
// Phase draft 966a5805c9b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dragoon's Wyvern
static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = Printed::DragoonsWyvern
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &HERO, 1))])
    .card()
    .creating(&[&HERO]);
