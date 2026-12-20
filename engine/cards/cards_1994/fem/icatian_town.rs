// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Town {5}{W}
//! Sorcery
//!
//! Create four 1/1 white Citizen creature tokens.
// End of the generated card header.
// Phase draft 79c3e56d0dfb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Icatian Town
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::IcatianTown
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &CITIZEN, 4))])
    .card()
    .creating(&[&CITIZEN]);
