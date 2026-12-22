// Generated from the card store by `just card header`: notes go below the end marker.
//! Tithe Drinker {W}{B}
//! Creature — Vampire, 2/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.
// Phase draft 5b9c95468611: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitheDrinker
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::EXTORT])
    .card();
