// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Swamp
//! Basic Snow Land — Swamp
//!
//! ({T}: Add {B}.)
// End of the generated card header.
// Phase draft 5f6210ad47aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredSwamp
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
