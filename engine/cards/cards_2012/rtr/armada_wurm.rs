// Generated from the card store by `just card header`: notes go below the end marker.
//! Armada Wurm {2}{G}{G}{W}{W}
//! Creature — Wurm, 5/5
//!
//! Trample
//! When this creature enters, create a 5/5 green Wurm creature token with trample.
// End of the generated card header.
// Phase draft 1e7a86a2d2dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Armada Wurm
static WURM: CardDef = Token::WurmToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::ArmadaWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &WURM, 1))])
    .card()
    .creating(&[&WURM]);
