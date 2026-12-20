// Generated from the card store by `just card header`: notes go below the end marker.
//! Preening Champion {2}{U}
//! Creature — Bird Knight, 2/2
//!
//! Flying
//! When this creature enters, create a 1/1 blue and red Elemental creature token.
// End of the generated card header.
// Phase draft 45ad83c08887: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Preening Champion
static ELEMENTAL: CardDef = Token::ElementalTokenUr.card();

pub static CARD: CardDef = Printed::PreeningChampion
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &ELEMENTAL, 1))])
    .card()
    .creating(&[&ELEMENTAL]);
