// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspiring Aeronaut {3}{U}
//! Creature — Human Artificer, 1/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Phase draft e36f04eb5850: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Aspiring Aeronaut
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AspiringAeronaut
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
