// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Trainer {3}{R}{R}
//! Creature — Human, 1/1
//!
//! When this creature enters, create a 4/4 red Dragon creature token with flying.
// End of the generated card header.
// Phase draft f22dc5d3295b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dragon Trainer
static DRAGON: CardDef = Token::DragonTokenR44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DragonTrainer
    .abilities(&[when_enters(&create_tokens(you(), &DRAGON, 1))])
    .card()
    .creating(&[&DRAGON]);
