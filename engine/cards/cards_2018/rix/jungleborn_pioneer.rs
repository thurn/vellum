// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungleborn Pioneer {2}{G}
//! Creature — Merfolk Scout, 2/2
//!
//! When this creature enters, create a 1/1 blue Merfolk creature token with hexproof. (It can't be
//! the target of spells or abilities your opponents control.)
// End of the generated card header.
// Phase draft bd5823061198: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Jungleborn Pioneer
static MERFOLK: CardDef = Token::MerfolkToken.keywords(Keywords::HEXPROOF).card();

pub static CARD: CardDef = Printed::JunglebornPioneer
    .abilities(&[when_enters(&create_tokens(you(), &MERFOLK, 1))])
    .card()
    .creating(&[&MERFOLK]);
