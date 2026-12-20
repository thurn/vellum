// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Thopterist {3}{U}
//! Creature — Vedalken Artificer, 3/2
//!
//! When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Phase draft f9936dc534fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Nimble Thopterist
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::NimbleThopterist
    .abilities(&[when_enters(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
