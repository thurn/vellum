// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin of the Bloodstained {3}{W}
//! Creature — Vampire Knight, 3/2
//!
//! When this creature enters, create a 1/1 white Vampire creature token with lifelink.
// End of the generated card header.
// Phase draft ab2b31be79b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Paladin of the Bloodstained
static VAMPIRE: CardDef = Token::VampireTokenW.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::PaladinOfTheBloodstained
    .abilities(&[when_enters(&create_tokens(you(), &VAMPIRE, 1))])
    .card()
    .creating(&[&VAMPIRE]);
