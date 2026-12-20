// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Cavalry {3}{W}
//! Sorcery
//!
//! Create two 2/2 white Knight creature tokens with vigilance.
// End of the generated card header.
// Phase draft caa77a29b075: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Call the Cavalry
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::CallTheCavalry
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &KNIGHT, 2))])
    .card()
    .creating(&[&KNIGHT]);
