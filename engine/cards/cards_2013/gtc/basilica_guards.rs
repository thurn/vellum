// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilica Guards {2}{W}
//! Creature — Human Soldier, 1/4
//!
//! Defender
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.
// Phase draft 79f6f5df9e2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasilicaGuards
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::EXTORT])
    .card();
