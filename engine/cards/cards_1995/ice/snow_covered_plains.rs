// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Plains
//! Basic Snow Land — Plains
//!
//! ({T}: Add {W}.)
// End of the generated card header.
// Phase draft 47a2f57f8dbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredPlains
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();
