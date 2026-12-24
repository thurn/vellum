// Generated from the card store by `just card header`: notes go below the end marker.
//! Armada Wurm {2}{G}{G}{W}{W}
//! Creature — Wurm, 5/5
//!
//! Trample
//! When this creature enters, create a 5/5 green Wurm creature token with trample.
// End of the generated card header.
// Provisional (unread 1e7a86a2d2dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Armada Wurm
static WURM: CardDef = Token::WurmToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::ArmadaWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &WURM, 1))])
    .card()
    .creating(&[&WURM]);
