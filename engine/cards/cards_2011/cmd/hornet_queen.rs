// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Queen {4}{G}{G}{G}
//! Creature — Insect, 2/2
//!
//! Flying, deathtouch
//! When this creature enters, create four 1/1 green Insect creature tokens with flying and
//! deathtouch.
// End of the generated card header.
// Phase draft 214bd9b1c05c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hornet Queen
static INSECT: CardDef = Token::InsectToken
    .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    .card();

pub static CARD: CardDef = Printed::HornetQueen
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[when_enters(&create_tokens(you(), &INSECT, 4))])
    .card()
    .creating(&[&INSECT]);
