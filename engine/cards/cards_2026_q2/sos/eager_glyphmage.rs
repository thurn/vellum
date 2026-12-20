// Generated from the card store by `just card header`: notes go below the end marker.
//! Eager Glyphmage {3}{W}
//! Creature — Cat Cleric, 3/3
//!
//! When this creature enters, create a 1/1 white and black Inkling creature token with flying.
// End of the generated card header.
// Phase draft 29b4b78f755a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Eager Glyphmage
static INKLING: CardDef = Token::InklingTokenWb11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EagerGlyphmage
    .abilities(&[when_enters(&create_tokens(you(), &INKLING, 1))])
    .card()
    .creating(&[&INKLING]);
