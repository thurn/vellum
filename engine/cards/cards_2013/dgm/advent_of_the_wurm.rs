// Generated from the card store by `just card header`: notes go below the end marker.
//! Advent of the Wurm {1}{G}{G}{W}
//! Instant
//!
//! Create a 5/5 green Wurm creature token with trample.
// End of the generated card header.
// Phase draft 68a7d167544f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Advent of the Wurm
static WURM: CardDef = Token::WurmToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::AdventOfTheWurm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WURM, 1))])
    .card()
    .creating(&[&WURM]);
