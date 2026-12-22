// Generated from the card store by `just card header`: notes go below the end marker.
//! Kingpin's Pet {1}{W}{B}
//! Creature — Thrull, 2/2
//!
//! Flying
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.
// Phase draft f704f0d06e3e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingpinsPet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::EXTORT])
    .card();
