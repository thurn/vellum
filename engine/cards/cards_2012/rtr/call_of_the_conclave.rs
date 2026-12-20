// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Conclave {G}{W}
//! Sorcery
//!
//! Create a 3/3 green Centaur creature token.
// End of the generated card header.
// Phase draft 42fab26fc237: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Call of the Conclave
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::CallOfTheConclave
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &CENTAUR, 1))])
    .card()
    .creating(&[&CENTAUR]);
