// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Surveillance {1}{W}
//! Enchantment Creature — Nightmare, 2/2
//!
//! Vigilance
//! Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it
//! into your graveyard.)
// End of the generated card header.
// Phase draft 0659fbae05b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfSurveillance
    .keywords(Keywords::VIGILANCE)
    .abilities(&[whenever_attacks(&surveil(you(), 1))])
    .card();
