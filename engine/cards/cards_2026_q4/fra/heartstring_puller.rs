// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartstring Puller {3}{R}
//! Creature — Elf Sorcerer, 3/1
//!
//! Trample
//! When this creature enters, create a 2/2 colorless Wizard Soldier creature token named Cadet.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Heartstring Puller
static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::HeartstringPuller
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &CADET, 1))])
    .card()
    .creating(&[&CADET]);
