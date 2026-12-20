// Generated from the card store by `just card header`: notes go below the end marker.
//! Revel of the Fallen God {3}{R}{R}{G}{G}
//! Sorcery
//!
//! Create four 2/2 red and green Satyr creature tokens with haste.
// End of the generated card header.
// Phase draft 08d2c761480f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Revel of the Fallen God
static SATYR: CardDef = Token::SatyrToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::RevelOfTheFallenGod
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SATYR, 4))])
    .card()
    .creating(&[&SATYR]);
