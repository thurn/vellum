// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Crawler {4}
//! Artifact Creature — Insect, 2/2
//!
//! When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Phase draft 8b122624e069: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Filigree Crawler
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FiligreeCrawler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
