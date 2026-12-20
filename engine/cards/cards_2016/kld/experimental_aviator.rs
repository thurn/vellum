// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Aviator {3}{U}{U}
//! Creature — Human Artificer, 0/3
//!
//! Flying
//! When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with
//! flying.
// End of the generated card header.
// Phase draft c262679ac38d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Experimental Aviator
static THOPTER: CardDef = Token::ThopterTokenC.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ExperimentalAviator
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &THOPTER, 2))])
    .card()
    .creating(&[&THOPTER]);
