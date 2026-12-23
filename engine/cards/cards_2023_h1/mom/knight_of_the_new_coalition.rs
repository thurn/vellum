// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the New Coalition {3}{W}
//! Creature — Human Knight, 2/2
//!
//! Vigilance
//! When this creature enters, create a 2/2 white and blue Knight creature token with vigilance.
// End of the generated card header.
// Phase draft 5eac4bd91bcb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Knight of the New Coalition
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::KnightOfTheNewCoalition
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&create_tokens(you(), &KNIGHT, 1))])
    .card()
    .creating(&[&KNIGHT]);
