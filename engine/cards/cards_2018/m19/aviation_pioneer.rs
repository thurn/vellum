// Generated from the card store by `just card header`: notes go below the end marker.
//! Aviation Pioneer {2}{U}
//! Creature — Human Artificer, 1/2
//!
//! When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Phase draft 76ad7f36841a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Aviation Pioneer
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AviationPioneer
    .abilities(&[when_enters(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
