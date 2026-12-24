// Generated from the card store by `just card header`: notes go below the end marker.
//! Advent of the Wurm {1}{G}{G}{W}
//! Instant
//!
//! Create a 5/5 green Wurm creature token with trample.
// End of the generated card header.
// Provisional (unread 68a7d167544f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Advent of the Wurm
static WURM: CardDef = Token::WurmToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::AdventOfTheWurm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WURM, 1))])
    .card()
    .creating(&[&WURM]);
