// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodmate Dragon {3}{B}{R}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature enters, create a 4/4 red Dragon creature token with flying.
// End of the generated card header.
// Phase draft acd95d13b86b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Broodmate Dragon
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BroodmateDragon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &DRAGON, 1))])
    .card()
    .creating(&[&DRAGON]);
