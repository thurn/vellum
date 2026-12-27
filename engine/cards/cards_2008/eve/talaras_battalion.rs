// Generated from the card store by `just card header`: notes go below the end marker.
//! Talara's Battalion {1}{G}
//! Creature — Elf Warrior, 4/3
//!
//! Cast this spell only if you've cast another green spell this turn.
//! Trample
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalarasBattalion
    .cast_only_if(&Condition::CastAnother(&Filter::Colors(Colors::GREEN)))
    .keywords(Keywords::TRAMPLE)
    .card();
