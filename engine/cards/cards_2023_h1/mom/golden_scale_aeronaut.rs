// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden-Scale Aeronaut {4}{W}
//! Creature — Dwarf Pilot, 2/3
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Flying
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenScaleAeronaut
    .keywords(Keywords::FLYING)
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(Keywords::FLYING)],
    )))])
    .card();
